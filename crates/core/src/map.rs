//! Map generation. The same spec and seed always give the same map.

use std::collections::BTreeMap;

use crate::{Hex, MapSpec};

/// The terrain id of every tile.
pub type Map = BTreeMap<Hex, String>;

pub fn generate(spec: &MapSpec, seed: u32) -> Map {
    let mut terrain = vec![spec.core_terrain.as_str()];
    terrain.extend(spec.rings.iter().flatten().map(String::as_str));
    let mut random = share_out(&spec.mix, usize::from(spec.tiles) - terrain.len());
    shuffle(&mut random, seed);
    terrain.extend(random);
    let mut map: Map = positions(terrain.len())
        .into_iter()
        .zip(terrain.into_iter().map(str::to_owned))
        .collect();
    map.extend(spec.fixed.clone());
    map
}

/// The centre, then ring by ring, each from the east going counterclockwise.
pub(crate) fn positions(count: usize) -> Vec<Hex> {
    // Towards the northwest, west, southwest, southeast, east and northeast.
    const SIDES: [(i32, i32); 6] = [(0, -1), (-1, 0), (-1, 1), (0, 1), (1, 0), (1, -1)];
    let mut found = vec![Hex::CENTRE];
    let mut radius = 0;
    while found.len() < count {
        radius += 1;
        let mut hex = Hex { q: radius, r: 0 };
        for (q, r) in SIDES {
            for _ in 0..radius {
                found.push(hex);
                hex = Hex {
                    q: hex.q + q,
                    r: hex.r + r,
                };
            }
        }
    }
    found.truncate(count);
    found
}

/// Terrain for `tiles` tiles, in the exact proportions of the mix. Tiles left
/// over from rounding down go to the types that lost the most.
fn share_out(mix: &BTreeMap<String, u16>, tiles: usize) -> Vec<&str> {
    let tiles = tiles as u64;
    let total: u64 = mix.values().map(|&w| u64::from(w)).sum();
    let mut shares: Vec<(&str, u64, u64)> = mix
        .iter()
        .map(|(id, &weight)| {
            let exact = tiles * u64::from(weight);
            (id.as_str(), exact / total, exact % total)
        })
        .collect();
    let given: u64 = shares.iter().map(|&(_, count, _)| count).sum();
    // A stable sort, so ties go in id order.
    shares.sort_by_key(|&(_, _, lost)| std::cmp::Reverse(lost));
    let mut left = tiles - given;
    for (_, count, _) in &mut shares {
        if left == 0 {
            break;
        }
        *count += 1;
        left -= 1;
    }
    shares.sort_unstable();
    shares
        .into_iter()
        .flat_map(|(id, count, _)| (0..count).map(move |_| id))
        .collect()
}

/// Fisher-Yates.
fn shuffle(items: &mut [&str], seed: u32) {
    let mut state = u64::from(seed);
    let mut unswapped = items.len();
    for bound in (2..=items.len() as u64).rev() {
        let pick = next_random(&mut state) % bound;
        unswapped -= 1;
        // `pick` is below the number of items, so it always fits.
        if let Ok(pick) = usize::try_from(pick) {
            items.swap(unswapped, pick);
        }
    }
}

/// `SplitMix64`. Written out here so that no library update can change maps.
fn next_random(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn spec(tiles: u16, mix: &[(&str, u16)]) -> MapSpec {
        MapSpec {
            name: None,
            tiles,
            seed: 0,
            core_terrain: "core".to_owned(),
            rings: Vec::new(),
            fixed: BTreeMap::new(),
            start: BTreeSet::new(),
            mix: mix.iter().map(|&(id, w)| (id.to_owned(), w)).collect(),
        }
    }

    fn counts(map: &Map) -> BTreeMap<&str, usize> {
        let mut counts = BTreeMap::new();
        for terrain in map.values() {
            *counts.entry(terrain.as_str()).or_default() += 1;
        }
        counts
    }

    /// Reference output of `SplitMix64` for seed 0.
    #[test]
    fn random_numbers_match_the_reference() {
        let mut state = 0;
        assert_eq!(next_random(&mut state), 0xE220_A839_7B1D_CDAF);
        assert_eq!(next_random(&mut state), 0x6E78_9E6A_A1B9_65F4);
    }

    #[test]
    fn mix_is_exact_for_every_seed() {
        let spec = spec(21, &[("a", 10), ("b", 6), ("c", 4), ("none", 0)]);
        for seed in 0..50 {
            let expected = BTreeMap::from([("a", 10), ("b", 6), ("c", 4), ("core", 1)]);
            assert_eq!(counts(&generate(&spec, seed)), expected);
        }
    }

    #[test]
    fn fixed_tiles_replace_one_and_leave_the_rest() {
        let mut spec = spec(20, &[("a", 1), ("b", 1)]);
        let mut expected = generate(&spec, 5);
        let tile = Hex { q: 0, r: 2 };
        spec.fixed.insert(tile, "ruins".to_owned());
        expected.insert(tile, "ruins".to_owned());
        assert_eq!(generate(&spec, 5), expected);
    }

    #[test]
    fn rounding_favours_the_largest_loss() {
        // Exact shares of 10 tiles: 6.67, 2.22, 1.11.
        let map = generate(&spec(11, &[("a", 6), ("b", 2), ("c", 1)]), 0);
        let expected = BTreeMap::from([("a", 7), ("b", 2), ("c", 1), ("core", 1)]);
        assert_eq!(counts(&map), expected);
    }

    #[test]
    fn seed_decides_the_layout() {
        let spec = spec(61, &[("a", 1), ("b", 1)]);
        assert_eq!(generate(&spec, 7), generate(&spec, 7));
        let layouts: BTreeSet<Map> = (0..20).map(|seed| generate(&spec, seed)).collect();
        assert_eq!(layouts.len(), 20);
    }

    #[test]
    fn rings_are_the_same_for_every_seed() {
        let ring = |ids: &[&str]| ids.iter().map(|&id| id.to_owned()).collect::<Vec<_>>();
        let mut spec = spec(20, &[("a", 1), ("b", 1)]);
        spec.rings = vec![
            ring(&["e", "ne", "nw", "w", "sw", "se"]),
            ring(&[
                "E", "2", "3", "4", "5", "6", "W", "8", "9", "10", "11", "12",
            ]),
        ];
        for seed in 0..20 {
            let map = generate(&spec, seed);
            let at = |q, r| map[&Hex { q, r }].as_str();
            let first = [
                at(1, 0),
                at(1, -1),
                at(0, -1),
                at(-1, 0),
                at(-1, 1),
                at(0, 1),
            ];
            assert_eq!(first, ["e", "ne", "nw", "w", "sw", "se"]);
            assert_eq!((at(2, 0), at(2, -1), at(2, -2)), ("E", "2", "3"));
            assert_eq!((at(-2, 0), at(1, 1)), ("W", "12"));
            assert!(["a", "b"].contains(&at(3, 0)));
        }
    }

    /// Replays store only the seed, so a change here breaks them.
    #[test]
    fn layouts_never_change() {
        let map = generate(&spec(8, &[("a", 3), ("b", 3), ("c", 1)]), 1);
        let layout: Vec<&str> = map.values().map(String::as_str).collect();
        assert_eq!(layout, ["b", "a", "b", "core", "a", "c", "b", "a"]);
    }

    #[test]
    fn every_size_is_connected() {
        for tiles in 1..=100 {
            let map = generate(&spec(tiles, &[("a", 1)]), 0);
            assert_eq!(map.len(), usize::from(tiles));
            assert_eq!(map[&Hex::CENTRE], "core");
            let mut reached = BTreeSet::from([Hex::CENTRE]);
            let mut queue = vec![Hex::CENTRE];
            while let Some(hex) = queue.pop() {
                for next in hex.neighbours() {
                    if map.contains_key(&next) && reached.insert(next) {
                        queue.push(next);
                    }
                }
            }
            assert_eq!(reached.len(), map.len(), "{tiles} tiles");
        }
    }
}
