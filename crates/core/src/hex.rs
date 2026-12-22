use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer, de};

/// A tile position in axial coordinates. The core base is at (0, 0).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Hex {
    pub q: i32,
    pub r: i32,
}

impl Hex {
    pub const CENTRE: Hex = Hex { q: 0, r: 0 };

    pub fn neighbours(self) -> [Hex; 6] {
        [(1, 0), (1, -1), (0, -1), (-1, 0), (-1, 1), (0, 1)].map(|(q, r)| Hex {
            q: self.q.saturating_add(q),
            r: self.r.saturating_add(r),
        })
    }

    /// Number of steps between two tiles.
    pub fn distance(self, other: Hex) -> u32 {
        let q = i64::from(self.q) - i64::from(other.q);
        let r = i64::from(self.r) - i64::from(other.r);
        let steps = q.abs().max(r.abs()).max((q + r).abs());
        u32::try_from(steps).unwrap_or(u32::MAX)
    }
}

impl fmt::Display for Hex {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{}", self.q, self.r)
    }
}

/// As `"q,r"`, because JSON only allows text as keys.
impl Serialize for Hex {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Hex {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        let parse = || {
            let (q, r) = text.split_once(',')?;
            Some(Hex {
                q: q.parse().ok()?,
                r: r.parse().ok()?,
            })
        };
        parse().ok_or_else(|| de::Error::custom(format!("`{text}` is not a tile like \"1,-2\"")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn neighbours_are_distinct_and_mutual() {
        let hex = Hex { q: 3, r: -5 };
        let neighbours = BTreeSet::from(hex.neighbours());
        assert_eq!(neighbours.len(), 6);
        assert!(!neighbours.contains(&hex));
        for neighbour in neighbours {
            assert!(neighbour.neighbours().contains(&hex));
        }
    }

    #[test]
    fn extreme_positions_do_not_overflow() {
        let _ = Hex {
            q: i32::MAX,
            r: i32::MIN,
        }
        .neighbours();
    }
}
