# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
`kybos`, `kybos-protocol` and `kybos-btleplug` share one version.
`kybos-esp` has its own version and stays at 0.0.0 until it is implemented.

## [Unreleased]

## [0.2.0] - 2026-12-18

### Changed

- `roll` example: LEDs now blink briefly when a die connects and when a roll
  starts, instead of staying on. This saves the dice battery.

### Fixed

- `roll` example: Ctrl+C now stops the program cleanly. It stops the blinking,
  turns the LEDs off and disconnects every die before exiting.

### Added

- Repository README with an overview of the crates, usage, development and
  publishing notes.
- This changelog.

## [0.1.0] - 2026-12-18

### Added

- `kybos-protocol` (`no_std`, no dependency):
  - GATT UUIDs and the advertised name prefix;
  - encoding of every command: LEDs, blinking, battery, body color, init,
    taps, detection settings;
  - decoding of every notification: roll start, the four kinds of stable
    events, battery, body color, charging, taps;
  - face detection for the D4, D6, D8, D10, D10X, D12 and D20 shells.
- `kybos-btleplug`, the transport for PC and Raspberry Pi, async on tokio:
  - `scan` finds dice;
  - `Die` connects to a die, reads battery and body color, and controls
    the LEDs;
  - `merge` combines the events of several dice into one stream, each event
    tagged with the die that sent it and the time it was received;
  - `roll` example.
- `kybos` facade, with the `btleplug` feature.

## [0.0.0] - 2026-12-18

### Added

- Empty crates `kybos`, `kybos-protocol`, `kybos-btleplug` and `kybos-esp`,
  published to reserve the names.
