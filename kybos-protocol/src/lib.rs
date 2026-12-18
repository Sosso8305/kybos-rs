//! Transport-independent protocol for GoDice smart dice.
//!
//! This crate encodes the commands sent to a die and decodes the
//! notifications it sends back. It has no Bluetooth dependency and no
//! async runtime: transports such as `kybos-btleplug` use it to talk to
//! the hardware.
//!
//! - [`gatt`]: service and characteristic UUIDs, advertised name prefix.
//! - [`Command`]: messages written by the host to the die.
//! - [`Event`]: messages notified by the die to the host.
//! - [`Shell`]: turns the accelerometer vector of a stable die into a face value.
//!
//! Unofficial library, not affiliated with Particula.
#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod color;
mod command;
mod event;
pub mod gatt;
mod shell;

pub use color::{DieColor, Rgb};
pub use command::{Command, EncodedCommand, PulseOptions};
pub use event::{Event, ParseError, StableKind, Vector};
pub use shell::Shell;
