//! Connects to up to three dice, lights them, prints their battery level, then
//! prints every roll and which die settled first.
//!
//! Run with: `cargo run -p kybos-btleplug --example roll`

use std::time::Duration;

use futures::StreamExt;
use kybos_btleplug::{Die, DieEvent, Rgb, Shell, StableKind, default_adapter, merge, scan};

const COLORS: [Rgb; 3] = [Rgb::RED, Rgb::GREEN, Rgb::BLUE];

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let adapter = default_adapter().await?;
    println!("Scanning for dice...");
    let found = scan(&adapter, 3, Duration::from_secs(15)).await?;
    if found.is_empty() {
        println!("No die found. Shake the dice to wake them up and try again.");
        return Ok(());
    }

    let mut dice = Vec::new();
    for (die, color) in found.iter().zip(COLORS) {
        let die = Die::connect(die, Shell::D6).await?;
        die.set_color(color).await?;
        println!("{}: battery {}%", die.id(), die.battery_level().await?);
        dice.push(die);
    }

    println!("Roll the dice (Ctrl+C to quit).");
    let mut events = merge(&dice);
    let mut rolling = 0usize;
    let mut settled = Vec::new();
    while let Some(n) = events.next().await {
        match n.event {
            DieEvent::Rolling => {
                if rolling == 0 {
                    settled.clear();
                }
                rolling += 1;
            }
            DieEvent::Settled {
                face,
                kind: StableKind::Stable,
                ..
            } => {
                rolling = rolling.saturating_sub(1);
                settled.push((n.die.clone(), face));
                println!("{} -> {face}", n.die);
                if rolling == 0 {
                    let (first, face) = &settled[0];
                    println!("Settled first: {first} ({face})");
                }
            }
            DieEvent::Disconnected => println!("{} disconnected", n.die),
            _ => {}
        }
    }
    Ok(())
}
