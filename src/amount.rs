use std::fmt;

use serde::{Deserialize, Serialize};

/// Type-safe monetary amount stored in minor units (piastres / halalas / fils).
///
/// Helps prevent mixing up major units (e.g. `100` EGP) with minor units
/// (`10000` piastres) when creating Paymob intentions or issuing refunds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Amount(u64);

impl Amount {
    /// Creates an [`Amount`] from minor units (e.g. `10000` for `100.00 EGP`).
    pub const fn from_minor(minor: u64) -> Self {
        Self(minor)
    }

    /// Creates an [`Amount`] from major and minor units (e.g. `(100, 50)` for `100.50`).
    ///
    /// Returns `None` if `minor >= 100` or if the calculation overflows `u64`.
    pub fn from_major(major: u64, minor: u64) -> Option<Self> {
        if minor >= 100 {
            return None;
        }
        major.checked_mul(100)?.checked_add(minor).map(Self)
    }

    /// Returns the raw amount in minor units.
    pub const fn as_minor(self) -> u64 {
        self.0
    }

    /// Formats the amount as `major.minor` (e.g. `"100.00"`).
    pub fn to_major_string(self) -> String {
        format!("{}.{:02}", self.0 / 100, self.0 % 100)
    }
}

impl fmt::Display for Amount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{:02}", self.0 / 100, self.0 % 100)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_major_and_minor_units_safely() {
        let amt = Amount::from_major(100, 50).expect("valid amount");
        assert_eq!(amt.as_minor(), 10050);
        assert_eq!(amt.to_major_string(), "100.50");
        assert_eq!(amt.to_string(), "100.50");
        assert_eq!(Amount::from_minor(10000).to_major_string(), "100.00");
        assert!(Amount::from_major(10, 100).is_none());
        assert!(Amount::from_major(u64::MAX, 0).is_none());
    }
}
