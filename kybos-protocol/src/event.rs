use core::fmt;

use crate::DieColor;

/// Accelerometer reading of a stable die, each axis as a signed byte.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Vector {
    /// X axis.
    pub x: i8,
    /// Y axis.
    pub y: i8,
    /// Z axis.
    pub z: i8,
}

impl Vector {
    /// Builds a vector from its three axes.
    pub const fn new(x: i8, y: i8, z: i8) -> Self {
        Self { x, y, z }
    }

    fn from_bytes(bytes: &[u8]) -> Option<Self> {
        match *bytes {
            [x, y, z, ..] => Some(Self::new(x as i8, y as i8, z as i8)),
            _ => None,
        }
    }

    /// Squared Euclidean distance to `other`.
    pub(crate) fn distance_squared(&self, other: &Self) -> u32 {
        let d = |a: i8, b: i8| (i32::from(a) - i32::from(b)).unsigned_abs().pow(2);
        d(self.x, other.x) + d(self.y, other.y) + d(self.z, other.z)
    }
}

/// How a die came to rest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StableKind {
    /// Flat and stable after a roll.
    Stable,
    /// Stable after a short movement that the die does not count as a roll.
    Fake,
    /// Stable but tilted, not lying flat.
    Tilt,
    /// Stable after a small movement, such as the die being turned by hand.
    Move,
}

/// A message notified by the die to the host.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Event {
    /// The die started rolling.
    RollStart,
    /// The die came to rest. Use [`crate::Shell::face`] to get the face value.
    Stable {
        /// How the die came to rest.
        kind: StableKind,
        /// Accelerometer reading.
        vector: Vector,
    },
    /// Battery level, from 0 to 100 percent.
    BatteryLevel(u8),
    /// Color of the die body.
    Color(DieColor),
    /// Charging state changed.
    Charging(bool),
    /// The die was tapped once (when enabled).
    Tap,
    /// The die was tapped twice (when enabled).
    DoubleTap,
}

/// Error returned by [`Event::parse`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ParseError {
    /// The notification is empty.
    Empty,
    /// The notification starts with an unknown prefix.
    Unknown,
    /// The prefix is known but the payload is too short.
    Truncated,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Empty => "empty notification",
            Self::Unknown => "unknown notification",
            Self::Truncated => "truncated notification",
        })
    }
}

impl core::error::Error for ParseError {}

impl Event {
    /// Decodes a notification received from the die.
    pub fn parse(data: &[u8]) -> Result<Self, ParseError> {
        if data.is_empty() {
            return Err(ParseError::Empty);
        }
        let stable = |kind, offset: usize| {
            Vector::from_bytes(&data[offset..])
                .map(|vector| Self::Stable { kind, vector })
                .ok_or(ParseError::Truncated)
        };
        let byte_at = |offset: usize| data.get(offset).copied().ok_or(ParseError::Truncated);

        // Multi-byte prefixes are tested before the one-byte ones they start with.
        match data {
            [b'B', b'a', b't', ..] => byte_at(3).map(Self::BatteryLevel),
            [b'C', b'o', b'l', ..] => byte_at(3).map(|c| Self::Color(c.into())),
            [b'C', b'h', b'a', b'r', ..] => byte_at(4).map(|c| Self::Charging(c != 0)),
            [b'D', b'T', b'a', b'p', ..] => Ok(Self::DoubleTap),
            [b'T', b'a', b'p', ..] => Ok(Self::Tap),
            [b'F', b'S', ..] => stable(StableKind::Fake, 2),
            [b'T', b'S', ..] => stable(StableKind::Tilt, 2),
            [b'M', b'S', ..] => stable(StableKind::Move, 2),
            [b'S', ..] => stable(StableKind::Stable, 1),
            [b'R', ..] => Ok(Self::RollStart),
            _ => Err(ParseError::Unknown),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stable(kind: StableKind, x: i8, y: i8, z: i8) -> Event {
        Event::Stable {
            kind,
            vector: Vector::new(x, y, z),
        }
    }

    #[test]
    fn parses_rolls() {
        assert_eq!(Event::parse(b"R"), Ok(Event::RollStart));
        assert_eq!(
            Event::parse(&[b'S', 0xC0, 0, 64]),
            Ok(stable(StableKind::Stable, -64, 0, 64))
        );
        assert_eq!(
            Event::parse(&[b'F', b'S', 1, 2, 0xFF]),
            Ok(stable(StableKind::Fake, 1, 2, -1))
        );
        assert_eq!(
            Event::parse(&[b'T', b'S', 1, 2, 3]),
            Ok(stable(StableKind::Tilt, 1, 2, 3))
        );
        assert_eq!(
            Event::parse(&[b'M', b'S', 1, 2, 3]),
            Ok(stable(StableKind::Move, 1, 2, 3))
        );
    }

    #[test]
    fn parses_status() {
        assert_eq!(Event::parse(b"Bat\x55"), Ok(Event::BatteryLevel(85)));
        assert_eq!(Event::parse(b"Col\x03"), Ok(Event::Color(DieColor::Blue)));
        assert_eq!(Event::parse(b"Char\x01"), Ok(Event::Charging(true)));
        assert_eq!(Event::parse(b"Char\x00"), Ok(Event::Charging(false)));
        assert_eq!(Event::parse(b"Tap"), Ok(Event::Tap));
        assert_eq!(Event::parse(b"DTap"), Ok(Event::DoubleTap));
    }

    #[test]
    fn rejects_bad_input() {
        assert_eq!(Event::parse(&[]), Err(ParseError::Empty));
        assert_eq!(Event::parse(b"X"), Err(ParseError::Unknown));
        assert_eq!(Event::parse(b"Bat"), Err(ParseError::Truncated));
        assert_eq!(Event::parse(&[b'S', 1, 2]), Err(ParseError::Truncated));
        assert_eq!(Event::parse(&[b'T', b'S', 1]), Err(ParseError::Truncated));
    }
}
