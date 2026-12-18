# kybos-rs

Unofficial Rust library for GoDice smart dice. Not affiliated with Particula.


kybos connects Rust programs to GoDice over Bluetooth LE. It covers:

- connecting to several dice at once;
- reading roll results;
- reading the battery level and body color;
- controlling the LEDs.

It runs on PC (Windows, macOS, Linux) and Raspberry Pi. ESP32 support is planned.

## Crates

This repository is a Cargo workspace:

| Crate | Version | Role |
|-------|---------|------|
| [`kybos`](kybos/) | 0.1 | Single entry point. Re-exports the protocol and the transport chosen with a feature. |
| [`kybos-protocol`](kybos-protocol/) | 0.1 | BLE message encoding and decoding, face detection for every shell. `no_std`, no dependency. |
| [`kybos-btleplug`](kybos-btleplug/) | 0.1 | PC and Raspberry Pi transport on [btleplug](https://crates.io/crates/btleplug), async on tokio. |
| [`kybos-esp`](kybos-esp/) | 0.0 | ESP32 transport. Name reserved, not implemented yet. |

```text
            kybos
     (feature "btleplug")
       /             \
kybos-btleplug        |  re-exports
       \             /
        kybos-protocol
```

## Usage

```toml
[dependencies]
kybos = { version = "0.1", features = ["btleplug"] }
tokio = { version = "1", features = ["full"] }
futures = "0.3"
```

```rust,ignore
use std::time::Duration;
use futures::StreamExt;
use kybos::btleplug::{Die, DieEvent, Rgb, Shell, default_adapter, merge, scan};

#[tokio::main]
async fn main() -> Result<(), kybos::btleplug::Error> {
    let adapter = default_adapter().await?;
    let found = scan(&adapter, 3, Duration::from_secs(10)).await?;

    let mut dice = Vec::new();
    for die in &found {
        let die = Die::connect(die, Shell::D6).await?;
        println!("{}: battery {}%", die.id(), die.battery_level().await?);
        dice.push(die);
    }
    dice[0].set_color(Rgb::BLUE).await?;

    let mut events = merge(&dice);
    while let Some(n) = events.next().await {
        if let DieEvent::Settled { face, .. } = n.event {
            println!("{} rolled {face}", n.die);
        }
    }
    Ok(())
}
```

Each `Notification` carries the die that sent it and the time it was received.
Compare these times to find which die settled first.

## Supported features

| Feature | API |
|---------|-----|
| Scan for dice | `scan(&adapter, count, timeout)` |
| Several dice at once | one `Die` per die, `merge(&dice)` for a single event stream |
| Roll start and result | `DieEvent::Rolling`, `DieEvent::Settled { face, .. }` |
| Shells D4, D6, D8, D10, D10X, D12, D20 | `Shell`, `Die::set_shell` |
| Battery level, charging state | `Die::battery_level`, `DieEvent::Charging` |
| Body color | `Die::color` |
| LEDs | `set_color`, `set_leds`, `pulse`, `stop_pulse`, `leds_off` |
| Taps | `Die::enable_taps`, `DieEvent::Tap`, `DieEvent::DoubleTap` |

## Development

You need Rust 1.85 or later. On Linux and Raspberry Pi, btleplug also needs
BlueZ and the D-Bus headers:

```sh
sudo apt install libdbus-1-dev pkg-config
```

Common commands:

```sh
cargo test --workspace --all-features
cargo clippy --workspace --all-features --all-targets
cargo doc --workspace --all-features --no-deps --open

# Hardware test: connects up to three dice and prints every roll.
cargo run -p kybos-btleplug --example roll
```

Shake the dice before scanning to wake them up.


## Credits

GoDice is a trademark of Particula Ltd. This project is not affiliated with,
endorsed by or sponsored by Particula.

## License

[MIT](LICENSE)
