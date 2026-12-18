//! Connects to up to three dice, blinks each one in its own color, prints
//! their battery level, then prints every roll and which die settled first.
//!
//! LEDs only blink briefly (when connected and when a roll starts) and are
//! never left on, to save the dice battery.
//!
//! Run with: `cargo run -p kybos-btleplug --example roll`

use std::time::Duration;

use futures::StreamExt;
use kybos_btleplug::{
    Die, DieEvent, PulseOptions, Rgb, Shell, StableKind, default_adapter, merge, scan,
};

const COLORS: [Rgb; 3] = [Rgb::RED, Rgb::GREEN, Rgb::BLUE];

/// Blinks the die three times (200 ms on, 200 ms off); the LEDs end off.
async fn blink(die: &Die, color: Rgb) -> kybos_btleplug::Result<()> {
    die.pulse(PulseOptions::new(3, 20, 20, color)).await
}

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
        blink(&die, color).await?;
        println!("{}: battery {}%", die.id(), die.battery_level().await?);
        dice.push((die, color));
    }

    println!("Roll the dice (Ctrl+C to quit).");
    let mut events = merge(dice.iter().map(|(die, _)| die));
    let mut rolling = 0usize;
    let mut settled = Vec::new();
    loop {
        let n = tokio::select! {
            n = events.next() => match n {
                Some(n) => n,
                None => break,
            },
            _ = tokio::signal::ctrl_c() => {
                println!("Stopping...");
                break;
            }
        };
        match n.event {
            DieEvent::Rolling => {
                if rolling == 0 {
                    settled.clear();
                }
                rolling += 1;
                if let Some((die, color)) = dice.iter().find(|(die, _)| *die.id() == n.die) {
                    // A failed blink must not stop the program.
                    if let Err(e) = blink(die, *color).await {
                        eprintln!("{}: blink failed: {e}", n.die);
                    }
                }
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

    // Leave the dice dark and free for the next program. Errors are ignored:
    // a die may already be disconnected.
    for (die, _) in &dice {
        let _ = die.stop_pulse().await;
        let _ = die.leds_off().await;
        let _ = die.disconnect().await;
    }
    println!("Disconnected.");
    Ok(())
}
