# kybos-protocol

Transport-independent BLE protocol for GoDice smart dice: GATT UUIDs, command
encoding, notification decoding and face detection for every shell
(D4, D6, D8, D10, D10X, D12, D20).

`no_std`, no dependency, no async runtime. Used by `kybos-btleplug` and
re-exported by [`kybos`](https://crates.io/crates/kybos).

```rust
use kybos_protocol::{Command, Event, Rgb, Shell};

let bytes = Command::SetLeds(Rgb::RED, Rgb::RED).encode();
assert_eq!(bytes.as_bytes(), &[0x08, 255, 0, 0, 255, 0, 0]);

if let Ok(Event::Stable { vector, .. }) = Event::parse(&[b'S', 64, 0, 0]) {
    assert_eq!(Shell::D6.face(vector), 6);
}
```

Unofficial library, not affiliated with Particula. GoDice is a trademark of Particula Ltd.

## License

MIT
