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
