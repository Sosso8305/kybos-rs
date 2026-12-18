use std::time::Duration;

use btleplug::api::{Central, Manager as _, Peripheral as _, ScanFilter};
use btleplug::platform::{Adapter, Manager, Peripheral};
use kybos_protocol::gatt;
use tokio::time::{Instant, sleep};

use crate::{Error, Result};

/// How often the adapter is polled for new devices while scanning.
const POLL_INTERVAL: Duration = Duration::from_millis(250);

/// A die found by [`scan`], not connected yet.
#[derive(Debug, Clone)]
pub struct FoundDie {
    /// The Bluetooth device.
    pub peripheral: Peripheral,
    /// Advertised name, such as `GoDice_1A2B3C_K_v04`.
    pub name: String,
    /// Signal strength when found, in dBm.
    pub rssi: Option<i16>,
}

/// Returns the first Bluetooth adapter of the system.
pub async fn default_adapter() -> Result<Adapter> {
    let manager = Manager::new().await?;
    manager
        .adapters()
        .await?
        .into_iter()
        .next()
        .ok_or(Error::NoAdapter)
}

/// Scans for dice until `count` are found or `timeout` expires.
///
/// Returns the dice found, possibly fewer than `count`, sorted by name so that
/// the order is stable from one run to the next.
pub async fn scan(adapter: &Adapter, count: usize, timeout: Duration) -> Result<Vec<FoundDie>> {
    adapter.start_scan(ScanFilter::default()).await?;
    let deadline = Instant::now() + timeout;
    let found = loop {
        let found = dice_in(adapter).await?;
        if found.len() >= count || Instant::now() >= deadline {
            break found;
        }
        sleep(POLL_INTERVAL).await;
    };
    adapter.stop_scan().await?;
    Ok(found)
}

async fn dice_in(adapter: &Adapter) -> Result<Vec<FoundDie>> {
    let mut found = Vec::new();
    for peripheral in adapter.peripherals().await? {
        let Some(properties) = peripheral.properties().await? else {
            continue;
        };
        let name = properties.local_name.or(properties.advertisement_name);
        if let Some(name) = name.filter(|n| gatt::is_die_name(n)) {
            found.push(FoundDie {
                peripheral,
                name,
                rssi: properties.rssi,
            });
        }
    }
    found.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(found)
}
