//! GATT layout of a die.
//!
//! A die exposes the Nordic UART Service: the host writes commands to the
//! [`WRITE_CHARACTERISTIC`] and receives events as notifications on the
//! [`NOTIFY_CHARACTERISTIC`]. No pairing or bonding is required.
//!
//! UUIDs are given as `u128` so that every transport can convert them to
//! its own UUID type (for example `uuid::Uuid::from_u128`).

/// Prefix of the advertised local name of every die, e.g. `GoDice_1A2B3C_K_v04`.
pub const NAME_PREFIX: &str = "GoDice_";

/// Primary service of the die.
pub const SERVICE: u128 = 0x6e400001_b5a3_f393_e0a9_e50e24dcca9e;

/// Characteristic the host writes commands to (with or without response).
pub const WRITE_CHARACTERISTIC: u128 = 0x6e400002_b5a3_f393_e0a9_e50e24dcca9e;

/// Characteristic the die sends events on, as notifications.
pub const NOTIFY_CHARACTERISTIC: u128 = 0x6e400003_b5a3_f393_e0a9_e50e24dcca9e;

/// Returns `true` if an advertised local name belongs to a die.
pub fn is_die_name(name: &str) -> bool {
    name.starts_with(NAME_PREFIX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_die_names() {
        assert!(is_die_name("GoDice_1A2B3C_K_v04"));
        assert!(!is_die_name("Speaker"));
        assert!(!is_die_name("godice_lowercase"));
    }
}
