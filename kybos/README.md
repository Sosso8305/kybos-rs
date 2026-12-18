# kybos

Unofficial Rust library for GoDice smart dice. Not affiliated with Particula.

Connect to GoDice over Bluetooth LE, read roll results, battery level and body
color, and control the LEDs. Several dice can be used at the same time.

## Usage

Choose a transport with a feature (none is enabled by default):

| Feature    | Transport                        | Platforms                 |
|------------|----------------------------------|---------------------------|
| `btleplug` | [`kybos-btleplug`], async, tokio | Windows, macOS, Linux, Raspberry Pi |

Without a feature, only the transport-independent protocol
([`kybos-protocol`]) is available, which is `no_std`.

```toml
[dependencies]
kybos = { version = "0.2", features = ["btleplug"] }
tokio = { version = "1", features = ["full"] }
futures = "0.3"
```

## Example (btleplug)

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

## Crates

- [`kybos-protocol`]: messages and face detection, `no_std`.
- [`kybos-btleplug`]: PC and Raspberry Pi transport.

GoDice is a trademark of Particula Ltd. This project is not affiliated with,
endorsed by or sponsored by Particula.

## License

MIT

[`kybos-protocol`]: https://crates.io/crates/kybos-protocol
[`kybos-btleplug`]: https://crates.io/crates/kybos-btleplug
