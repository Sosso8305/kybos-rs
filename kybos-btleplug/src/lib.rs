//! [btleplug] transport for GoDice smart dice, for PC and Raspberry Pi.
//!
//! The API is async and runs on [tokio]. Several dice can be connected at the
//! same time: each [`Die`] reads its notifications in a background task and
//! broadcasts them as [`Notification`]s, which [`merge`] combines into a
//! single stream for all dice.
//!
//! ```no_run
//! use std::time::Duration;
//! use futures::StreamExt;
//! use kybos_btleplug::{Die, DieEvent, Rgb, Shell, default_adapter, scan};
//!
//! # async fn run() -> Result<(), kybos_btleplug::Error> {
//! let adapter = default_adapter().await?;
//! let found = scan(&adapter, 3, Duration::from_secs(10)).await?;
//! let mut dice = Vec::new();
//! for die in &found {
//!     dice.push(Die::connect(die, Shell::D6).await?);
//! }
//! dice[0].set_color(Rgb::BLUE).await?;
//!
//! let mut events = kybos_btleplug::merge(&dice);
//! while let Some(n) = events.next().await {
//!     if let DieEvent::Settled { face, .. } = n.event {
//!         println!("{} rolled {face}", n.die);
//!     }
//! }
//! # Ok(())
//! # }
//! ```
//!
//! Unofficial library, not affiliated with Particula.
#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod die;
mod error;
mod scan;

pub use btleplug;
pub use kybos_protocol::*;

pub use die::{Die, DieEvent, DieId, Notification, merge};
pub use error::{Error, Result};
pub use scan::{FoundDie, default_adapter, scan};
