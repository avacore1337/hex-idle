use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer, de};

/// A non-negative quantity in millionths of a unit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Amount(i64);

impl Amount {
    /// Millionths in one unit.
    pub const UNIT: i64 = 1_000_000;
    pub const ZERO: Amount = Amount(0);
    pub const ONE: Amount = Amount(Amount::UNIT);
    /// The largest amount the game allows: 1e12 units.
    pub const MAX: Amount = Amount(1_000_000_000_000 * Amount::UNIT);

    pub(crate) fn is_zero(&self) -> bool {
        *self == Amount::ZERO
    }

    /// `None` if the value is negative or above [`Amount::MAX`].
    pub fn from_micros(micros: i64) -> Option<Amount> {
        (0..=Amount::MAX.0)
            .contains(&micros)
            .then_some(Amount(micros))
    }

    pub fn micros(self) -> i64 {
        self.0
    }

    /// Rounds down to a whole number of units.
    pub fn whole_units(self) -> Amount {
        Amount(self.0 - self.0 % Amount::UNIT)
    }

    /// [`Amount::MAX`] if the sum is larger.
    pub fn saturating_add(self, other: Amount) -> Amount {
        Amount((self.0 + other.0).min(Amount::MAX.0))
    }

    /// Zero if `other` is larger.
    pub fn saturating_sub(self, other: Amount) -> Amount {
        Amount((self.0 - other.0).max(0))
    }

    /// This many times `growth`. Rounds after each step, like the tables.
    pub fn grown(self, growth: Amount, steps: u16) -> Amount {
        let unit = i128::from(Amount::UNIT);
        let most = i128::from(Amount::MAX.0);
        let micros = (0..steps).fold(i128::from(self.0), |micros, _| {
            ((micros * i128::from(growth.0) + unit / 2) / unit).min(most)
        });
        i64::try_from(micros).map_or(Amount::MAX, Amount)
    }

    /// Parses a plain decimal such as `"15"` or `"0.75"` exactly.
    pub fn parse(text: &str) -> Result<Amount, String> {
        let invalid = || format!("`{text}` is not a plain decimal such as \"1.5\"");
        let (whole, fraction) = match text.split_once('.') {
            Some((_, "")) => return Err(invalid()),
            Some(parts) => parts,
            None => (text, ""),
        };
        let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
        if whole.is_empty() || !digits(whole) || !digits(fraction) {
            return Err(invalid());
        }
        if fraction.len() > 6 {
            return Err(format!("`{text}` has more than 6 decimals"));
        }
        // Only digits remain, so the only way to fail here is overflow.
        format!("{whole}{fraction:0<6}")
            .parse()
            .ok()
            .and_then(Amount::from_micros)
            .ok_or_else(|| format!("`{text}` is above the limit of 1e12"))
    }
}

/// The shortest decimal that [`Amount::parse`] reads back exactly.
impl fmt::Display for Amount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0 / Amount::UNIT)?;
        let fraction = format!("{:06}", self.0 % Amount::UNIT);
        match fraction.trim_end_matches('0') {
            "" => Ok(()),
            digits => write!(f, ".{digits}"),
        }
    }
}

impl Serialize for Amount {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

/// Data files write amounts as strings, so they never pass through a float.
impl<'de> Deserialize<'de> for Amount {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Visitor;
        impl de::Visitor<'_> for Visitor {
            type Value = Amount;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("a quoted decimal such as \"1.5\"")
            }
            fn visit_str<E: de::Error>(self, text: &str) -> Result<Amount, E> {
                Amount::parse(text).map_err(E::custom)
            }
        }
        deserializer.deserialize_str(Visitor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_exactly() {
        for (text, micros) in [
            ("0", 0),
            ("15", 15_000_000),
            ("0.7", 700_000),
            ("1.26", 1_260_000),
            ("0.000001", 1),
            ("1000000000000", Amount::MAX.micros()),
        ] {
            assert_eq!(Amount::parse(text).map(Amount::micros), Ok(micros));
        }
    }

    #[test]
    fn prints_what_it_parses() {
        for text in [
            "0",
            "15",
            "0.7",
            "1.26",
            "0.000001",
            "20.05",
            "1000000000000",
        ] {
            assert_eq!(Amount::parse(text).unwrap().to_string(), text);
        }
    }

    #[test]
    fn rejects_everything_else() {
        for text in [
            "",
            ".",
            ".5",
            "5.",
            "-1",
            "+1",
            "1e3",
            "1,5",
            " 1",
            "1.2.3",
            "0.0000001",
            "1000000000000.000001",
            "99999999999999999999",
        ] {
            assert!(Amount::parse(text).is_err(), "accepted `{text}`");
        }
    }
}
