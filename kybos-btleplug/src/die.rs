use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};
use std::time::Duration;

use btleplug::api::{Characteristic, Peripheral as _, WriteType};
use btleplug::platform::{Peripheral, PeripheralId};
use futures::{Stream, StreamExt};
use kybos_protocol::{
    Command, DieColor, Event, PulseOptions, Rgb, Shell, StableKind, Vector, gatt,
};
use tokio::sync::broadcast;
use tokio::task::JoinHandle;
use tokio::time::Instant;
use tokio_stream::wrappers::BroadcastStream;
use uuid::Uuid;

use crate::{Error, FoundDie, Result};

/// How long a request (battery, color) waits for the die to answer.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(3);

/// Number of notifications kept for slow subscribers before they lag.
const CHANNEL_CAPACITY: usize = 64;

/// Identifies a die: its advertised name, such as `GoDice_1A2B3C_K_v04`.
///
/// Unlike the Bluetooth address, the name is available on every platform and
/// does not change between connections.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DieId(Arc<str>);

impl DieId {
    /// The advertised name.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for DieId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Something that happened on a die.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DieEvent {
    /// The die started rolling.
    Rolling,
    /// The die came to rest.
    Settled {
        /// Face value, computed with the die's current [`Shell`].
        face: u8,
        /// How the die came to rest. A roll ends with [`StableKind::Stable`].
        kind: StableKind,
        /// Raw accelerometer reading.
        vector: Vector,
    },
    /// Battery level, from 0 to 100 percent.
    Battery(u8),
    /// Color of the die body.
    Color(DieColor),
    /// Charging state changed.
    Charging(bool),
    /// The die was tapped once (see [`Die::enable_taps`]).
    Tap,
    /// The die was tapped twice (see [`Die::enable_taps`]).
    DoubleTap,
    /// The connection was lost. No event follows.
    Disconnected,
}

/// An event from a die, with the die it comes from and when it was received.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notification {
    /// The die that sent the event.
    pub die: DieId,
    /// When the host received the event. Compare it between dice to know
    /// which one settled first.
    pub at: Instant,
    /// The event.
    pub event: DieEvent,
}

/// A connected die.
///
/// Cloning is cheap and gives another handle to the same connection. The
/// background task that reads notifications stops when the last handle is
/// dropped; the Bluetooth connection itself is closed with [`Die::disconnect`].
///
/// Must be created inside a tokio runtime.
#[derive(Clone)]
pub struct Die {
    inner: Arc<Inner>,
}

struct Inner {
    id: DieId,
    peripheral: Peripheral,
    write: Characteristic,
    shell: Arc<AtomicU8>,
    events: broadcast::Sender<Notification>,
    reader: JoinHandle<()>,
}

impl Drop for Inner {
    fn drop(&mut self) {
        self.reader.abort();
    }
}

impl fmt::Debug for Die {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Die")
            .field("id", &self.inner.id)
            .field("shell", &self.shell())
            .finish_non_exhaustive()
    }
}

fn shell_code(shell: Shell) -> u8 {
    Shell::ALL.iter().position(|s| *s == shell).unwrap_or(0) as u8
}

fn shell_from_code(code: u8) -> Shell {
    Shell::ALL
        .get(usize::from(code))
        .copied()
        .unwrap_or_default()
}

fn find_characteristic(peripheral: &Peripheral, uuid: u128) -> Result<Characteristic> {
    let uuid = Uuid::from_u128(uuid);
    peripheral
        .characteristics()
        .into_iter()
        .find(|c| c.uuid == uuid)
        .ok_or(Error::NotADie)
}

fn to_die_event(event: Event, shell: Shell) -> DieEvent {
    match event {
        Event::RollStart => DieEvent::Rolling,
        Event::Stable { kind, vector } => DieEvent::Settled {
            face: shell.face(vector),
            kind,
            vector,
        },
        Event::BatteryLevel(level) => DieEvent::Battery(level),
        Event::Color(color) => DieEvent::Color(color),
        Event::Charging(charging) => DieEvent::Charging(charging),
        Event::Tap => DieEvent::Tap,
        Event::DoubleTap => DieEvent::DoubleTap,
    }
}

impl Die {
    /// Connects to a die found by [`crate::scan`].
    pub async fn connect(found: &FoundDie, shell: Shell) -> Result<Self> {
        Self::connect_peripheral(found.peripheral.clone(), found.name.clone(), shell).await
    }

    /// Connects to a die from its Bluetooth device and advertised name.
    pub async fn connect_peripheral(
        peripheral: Peripheral,
        name: String,
        shell: Shell,
    ) -> Result<Self> {
        if !peripheral.is_connected().await? {
            peripheral.connect().await?;
        }
        peripheral.discover_services().await?;
        let write = find_characteristic(&peripheral, gatt::WRITE_CHARACTERISTIC)?;
        let notify = find_characteristic(&peripheral, gatt::NOTIFY_CHARACTERISTIC)?;

        // Open the stream before subscribing so that no event is missed.
        let mut stream = peripheral.notifications().await?;
        peripheral.subscribe(&notify).await?;

        let id = DieId(name.into());
        let shell = Arc::new(AtomicU8::new(shell_code(shell)));
        let (events, _) = broadcast::channel(CHANNEL_CAPACITY);

        let reader = {
            let id = id.clone();
            let shell = Arc::clone(&shell);
            let events = events.clone();
            let notify_uuid = notify.uuid;
            tokio::spawn(async move {
                while let Some(value) = stream.next().await {
                    if value.uuid != notify_uuid {
                        continue;
                    }
                    // Unknown or malformed notifications are ignored.
                    let Ok(event) = Event::parse(&value.value) else {
                        continue;
                    };
                    let shell = shell_from_code(shell.load(Ordering::Relaxed));
                    let _ = events.send(Notification {
                        die: id.clone(),
                        at: Instant::now(),
                        event: to_die_event(event, shell),
                    });
                }
                let _ = events.send(Notification {
                    die: id,
                    at: Instant::now(),
                    event: DieEvent::Disconnected,
                });
            })
        };

        Ok(Self {
            inner: Arc::new(Inner {
                id,
                peripheral,
                write,
                shell,
                events,
                reader,
            }),
        })
    }

    /// Identifier of the die (its advertised name).
    pub fn id(&self) -> &DieId {
        &self.inner.id
    }

    /// Bluetooth identifier of the device.
    pub fn peripheral_id(&self) -> PeripheralId {
        self.inner.peripheral.id()
    }

    /// The underlying Bluetooth device.
    pub fn peripheral(&self) -> &Peripheral {
        &self.inner.peripheral
    }

    /// Shell used to compute face values.
    pub fn shell(&self) -> Shell {
        shell_from_code(self.inner.shell.load(Ordering::Relaxed))
    }

    /// Changes the shell used to compute face values. Nothing is sent to the die.
    pub fn set_shell(&self, shell: Shell) {
        self.inner.shell.store(shell_code(shell), Ordering::Relaxed);
    }

    /// Receives the events of this die from now on.
    pub fn subscribe(&self) -> broadcast::Receiver<Notification> {
        self.inner.events.subscribe()
    }

    /// Stream of the events of this die from now on. Events missed by a slow
    /// consumer are skipped.
    pub fn events(&self) -> impl Stream<Item = Notification> + Send + Unpin + 'static {
        BroadcastStream::new(self.subscribe()).filter_map(|n| std::future::ready(n.ok()))
    }

    /// Sends a raw command to the die.
    pub async fn send(&self, command: Command) -> Result<()> {
        let bytes = command.encode();
        self.inner
            .peripheral
            .write(&self.inner.write, bytes.as_bytes(), WriteType::WithResponse)
            .await?;
        Ok(())
    }

    /// Sends `command` and waits for the first event `pick` accepts.
    async fn request<T>(
        &self,
        command: Command,
        pick: impl Fn(DieEvent) -> Option<T>,
    ) -> Result<T> {
        let mut events = self.subscribe();
        self.send(command).await?;
        let wait = async {
            loop {
                match events.recv().await {
                    Ok(Notification {
                        event: DieEvent::Disconnected,
                        ..
                    })
                    | Err(broadcast::error::RecvError::Closed) => return Err(Error::Disconnected),
                    Ok(n) => {
                        if let Some(value) = pick(n.event) {
                            return Ok(value);
                        }
                    }
                    Err(broadcast::error::RecvError::Lagged(_)) => {}
                }
            }
        };
        tokio::time::timeout(REQUEST_TIMEOUT, wait)
            .await
            .map_err(|_| Error::Timeout)?
    }

    /// Reads the battery level, from 0 to 100 percent.
    pub async fn battery_level(&self) -> Result<u8> {
        self.request(Command::BatteryLevel, |e| match e {
            DieEvent::Battery(level) => Some(level),
            _ => None,
        })
        .await
    }

    /// Reads the color of the die body.
    pub async fn color(&self) -> Result<DieColor> {
        self.request(Command::DieColor, |e| match e {
            DieEvent::Color(color) => Some(color),
            _ => None,
        })
        .await
    }

    /// Sets the two LEDs to different colors.
    pub async fn set_leds(&self, first: Rgb, second: Rgb) -> Result<()> {
        self.send(Command::SetLeds(first, second)).await
    }

    /// Sets both LEDs to the same color.
    pub async fn set_color(&self, color: Rgb) -> Result<()> {
        self.set_leds(color, color).await
    }

    /// Turns both LEDs off.
    pub async fn leds_off(&self) -> Result<()> {
        self.set_leds(Rgb::OFF, Rgb::OFF).await
    }

    /// Blinks the LEDs.
    pub async fn pulse(&self, pulse: PulseOptions) -> Result<()> {
        self.send(Command::PulseLeds(pulse)).await
    }

    /// Stops a blinking pattern started with [`Die::pulse`].
    pub async fn stop_pulse(&self) -> Result<()> {
        self.send(Command::StopPulse).await
    }

    /// Enables or disables [`DieEvent::Tap`] and [`DieEvent::DoubleTap`] events.
    pub async fn enable_taps(&self, single: bool, double: bool) -> Result<()> {
        self.send(Command::TapEvents(single)).await?;
        self.send(Command::DoubleTapEvents(double)).await
    }

    /// Whether the die is still connected.
    pub async fn is_connected(&self) -> Result<bool> {
        Ok(self.inner.peripheral.is_connected().await?)
    }

    /// Closes the Bluetooth connection.
    pub async fn disconnect(&self) -> Result<()> {
        self.inner.peripheral.disconnect().await?;
        Ok(())
    }
}

/// Combines the events of several dice into one stream, in the order they
/// are received.
pub fn merge<'a>(
    dice: impl IntoIterator<Item = &'a Die>,
) -> impl Stream<Item = Notification> + Send + Unpin + 'static {
    futures::stream::select_all(dice.into_iter().map(Die::events))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shell_codes_round_trip() {
        for shell in Shell::ALL {
            assert_eq!(shell_from_code(shell_code(shell)), shell);
        }
    }

    #[test]
    fn settled_events_carry_the_face() {
        let event = Event::Stable {
            kind: StableKind::Stable,
            vector: Vector::new(64, 0, 0),
        };
        assert_eq!(
            to_die_event(event, Shell::D6),
            DieEvent::Settled {
                face: 6,
                kind: StableKind::Stable,
                vector: Vector::new(64, 0, 0),
            }
        );
    }
}
