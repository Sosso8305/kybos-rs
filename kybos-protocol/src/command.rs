use crate::Rgb;

const OP_BATTERY_LEVEL: u8 = 0x03;
const OP_SET_LEDS: u8 = 0x08;
const OP_PULSE_LEDS: u8 = 0x10;
const OP_STOP_PULSE: u8 = 0x14;
const OP_DIE_COLOR: u8 = 0x17;
const OP_INIT: u8 = 0x19;
const OP_TAP: u8 = 0x31;
const OP_DOUBLE_TAP: u8 = 0x32;
const OP_DETECTION_SETTINGS: u8 = 0x65;

/// Largest encoded command, in bytes.
const MAX_LEN: usize = 10;

/// A blinking pattern for the die LEDs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PulseOptions {
    /// Number of blinks.
    pub count: u8,
    /// Time on, in units of 10 ms.
    pub on_time: u8,
    /// Time off, in units of 10 ms.
    pub off_time: u8,
    /// Color of the blinks.
    pub color: Rgb,
    /// Blink mode byte, sent as is.
    pub mode: u8,
    /// LED selection byte, sent as is.
    pub leds: u8,
}

impl PulseOptions {
    /// Blinks both LEDs `count` times in `color`, with the given on and off
    /// durations in units of 10 ms.
    pub const fn new(count: u8, on_time: u8, off_time: u8, color: Rgb) -> Self {
        Self {
            count,
            on_time,
            off_time,
            color,
            mode: 0,
            leds: 0,
        }
    }

    fn write_to(&self, out: &mut [u8]) {
        out.copy_from_slice(&[
            self.count,
            self.on_time,
            self.off_time,
            self.color.r,
            self.color.g,
            self.color.b,
            self.mode,
            self.leds,
        ]);
    }
}

/// A message written by the host to the die.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Command {
    /// Asks for the battery level; the die answers with [`crate::Event::BatteryLevel`].
    BatteryLevel,
    /// Asks for the body color; the die answers with [`crate::Event::Color`].
    DieColor,
    /// Sets the two LEDs. [`Rgb::OFF`] on both turns them off.
    SetLeds(Rgb, Rgb),
    /// Starts a blinking pattern.
    PulseLeds(PulseOptions),
    /// Stops a blinking pattern started with [`Command::PulseLeds`].
    StopPulse,
    /// Sets the roll sensitivity and plays a LED pattern.
    Init {
        /// Roll detection sensitivity.
        sensitivity: u8,
        /// LED pattern played on initialization.
        pulse: PulseOptions,
    },
    /// Enables or disables single tap events.
    TapEvents(bool),
    /// Enables or disables double tap events.
    DoubleTapEvents(bool),
    /// Tunes roll detection. Each byte is sent as is.
    DetectionSettings {
        /// Number of samples.
        samples_count: u8,
        /// Movement count.
        movement_count: u8,
        /// Face count.
        face_count: u8,
        /// Minimum flat angle, in degrees.
        min_flat_deg: u8,
        /// Maximum flat angle, in degrees.
        max_flat_deg: u8,
        /// Weak stable threshold.
        weak_stable: u8,
        /// Movement angle, in degrees.
        movement_deg: u8,
        /// Roll threshold.
        roll_threshold: u8,
    },
}

/// The bytes of an encoded [`Command`], ready to be written to the die.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EncodedCommand {
    bytes: [u8; MAX_LEN],
    len: usize,
}

impl EncodedCommand {
    /// The encoded bytes.
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes[..self.len]
    }
}

impl AsRef<[u8]> for EncodedCommand {
    fn as_ref(&self) -> &[u8] {
        self.as_bytes()
    }
}

impl Command {
    /// Encodes the command.
    pub fn encode(&self) -> EncodedCommand {
        let mut bytes = [0u8; MAX_LEN];
        let len = match *self {
            Self::BatteryLevel => {
                bytes[0] = OP_BATTERY_LEVEL;
                1
            }
            Self::DieColor => {
                bytes[0] = OP_DIE_COLOR;
                1
            }
            Self::SetLeds(first, second) => {
                bytes[..7].copy_from_slice(&[
                    OP_SET_LEDS,
                    first.r,
                    first.g,
                    first.b,
                    second.r,
                    second.g,
                    second.b,
                ]);
                7
            }
            Self::PulseLeds(pulse) => {
                bytes[0] = OP_PULSE_LEDS;
                pulse.write_to(&mut bytes[1..9]);
                9
            }
            Self::StopPulse => {
                bytes[0] = OP_STOP_PULSE;
                1
            }
            Self::Init { sensitivity, pulse } => {
                bytes[0] = OP_INIT;
                bytes[1] = sensitivity;
                pulse.write_to(&mut bytes[2..10]);
                10
            }
            Self::TapEvents(enabled) => {
                bytes[..2].copy_from_slice(&[OP_TAP, enabled.into()]);
                2
            }
            Self::DoubleTapEvents(enabled) => {
                bytes[..2].copy_from_slice(&[OP_DOUBLE_TAP, enabled.into()]);
                2
            }
            Self::DetectionSettings {
                samples_count,
                movement_count,
                face_count,
                min_flat_deg,
                max_flat_deg,
                weak_stable,
                movement_deg,
                roll_threshold,
            } => {
                bytes[..9].copy_from_slice(&[
                    OP_DETECTION_SETTINGS,
                    samples_count,
                    movement_count,
                    face_count,
                    min_flat_deg,
                    max_flat_deg,
                    weak_stable,
                    movement_deg,
                    roll_threshold,
                ]);
                9
            }
        };
        EncodedCommand { bytes, len }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_requests() {
        assert_eq!(Command::BatteryLevel.encode().as_bytes(), &[0x03]);
        assert_eq!(Command::DieColor.encode().as_bytes(), &[0x17]);
        assert_eq!(Command::StopPulse.encode().as_bytes(), &[0x14]);
    }

    #[test]
    fn encodes_leds() {
        let cmd = Command::SetLeds(Rgb::new(1, 2, 3), Rgb::new(4, 5, 6));
        assert_eq!(cmd.encode().as_bytes(), &[0x08, 1, 2, 3, 4, 5, 6]);
        let off = Command::SetLeds(Rgb::OFF, Rgb::OFF);
        assert_eq!(off.encode().as_bytes(), &[0x08, 0, 0, 0, 0, 0, 0]);
    }

    #[test]
    fn encodes_pulse_and_init() {
        let pulse = PulseOptions {
            mode: 7,
            leds: 8,
            ..PulseOptions::new(1, 2, 3, Rgb::new(4, 5, 6))
        };
        assert_eq!(
            Command::PulseLeds(pulse).encode().as_bytes(),
            &[0x10, 1, 2, 3, 4, 5, 6, 7, 8]
        );
        let init = Command::Init {
            sensitivity: 30,
            pulse,
        };
        assert_eq!(
            init.encode().as_bytes(),
            &[0x19, 30, 1, 2, 3, 4, 5, 6, 7, 8]
        );
    }

    #[test]
    fn encodes_taps_and_detection() {
        assert_eq!(Command::TapEvents(true).encode().as_bytes(), &[0x31, 1]);
        assert_eq!(
            Command::DoubleTapEvents(false).encode().as_bytes(),
            &[0x32, 0]
        );
        let settings = Command::DetectionSettings {
            samples_count: 1,
            movement_count: 2,
            face_count: 3,
            min_flat_deg: 4,
            max_flat_deg: 5,
            weak_stable: 6,
            movement_deg: 7,
            roll_threshold: 8,
        };
        assert_eq!(
            settings.encode().as_bytes(),
            &[0x65, 1, 2, 3, 4, 5, 6, 7, 8]
        );
    }
}
