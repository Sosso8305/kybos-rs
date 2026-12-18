/// An RGB color for the die LEDs, each channel from 0 to 255.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Rgb {
    /// Red channel.
    pub r: u8,
    /// Green channel.
    pub g: u8,
    /// Blue channel.
    pub b: u8,
}

impl Rgb {
    /// LEDs off.
    pub const OFF: Self = Self::new(0, 0, 0);
    /// Full red.
    pub const RED: Self = Self::new(255, 0, 0);
    /// Full green.
    pub const GREEN: Self = Self::new(0, 255, 0);
    /// Full blue.
    pub const BLUE: Self = Self::new(0, 0, 255);
    /// Full white.
    pub const WHITE: Self = Self::new(255, 255, 255);

    /// Builds a color from its three channels.
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }
}

/// Color of the die body (the color of its dots), as reported by the die.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DieColor {
    /// Black.
    Black,
    /// Red.
    Red,
    /// Green.
    Green,
    /// Blue.
    Blue,
    /// Yellow.
    Yellow,
    /// Orange.
    Orange,
    /// A code this version of the library does not know.
    Unknown(u8),
}

impl From<u8> for DieColor {
    fn from(code: u8) -> Self {
        match code {
            0 => Self::Black,
            1 => Self::Red,
            2 => Self::Green,
            3 => Self::Blue,
            4 => Self::Yellow,
            5 => Self::Orange,
            other => Self::Unknown(other),
        }
    }
}

impl From<DieColor> for u8 {
    fn from(color: DieColor) -> Self {
        match color {
            DieColor::Black => 0,
            DieColor::Red => 1,
            DieColor::Green => 2,
            DieColor::Blue => 3,
            DieColor::Yellow => 4,
            DieColor::Orange => 5,
            DieColor::Unknown(code) => code,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn die_color_round_trip() {
        for code in 0..=255u8 {
            assert_eq!(u8::from(DieColor::from(code)), code);
        }
        assert_eq!(DieColor::from(5), DieColor::Orange);
        assert_eq!(DieColor::from(9), DieColor::Unknown(9));
    }
}
