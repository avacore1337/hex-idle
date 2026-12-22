//! Map generation. The same spec and seed always give the same map.

use std::collections::BTreeMap;

use crate::{Hex, MapSpec};

/// The terrain id of every tile.
pub type Map = BTreeMap<Hex, String>;

pub fn generate(spec: &MapSpec, seed: u32) -> Map {
    let mut terrain = terrain_counts(spec);
    shuffle(&mut terrain, seed);
    terrain.insert(0, &spec.core_terrain);
    positions(spec.tiles)
        .into_iter()
        .zip(terrain.into_iter().map(str::to_owned))
        .collect()
}

/// The `count` positions closest to the centre, centre first.
fn positions(count: u16) -> Vec<Hex> {
    let mut found = vec![Hex::CENTRE];
    let mut radius: i32 = 0;
    while found.len() < usize::from(count) {
        radius += 1;
        for q in -radius..=radius {
            for r in -radius..=radius {
                let distance = i32::max(q.abs(), i32::max(r.abs(), (q + r).abs()));
                if distance == radius {
                    found.push(Hex { q, r });
                }
            }
        }
    }
    found.truncate(usize::from(count));
    found
}

/// Every tile except the core, in the exact proportions of the mix. Tiles left
/// over from rounding down go to the types that lost the most.
fn terrain_counts(spec: &MapSpec) -> Vec<&str> {
    let tiles = u64::from(spec.tiles.saturating_sub(1));
    let total: u64 = spec.mix.values().map(|&w| u64::from(w)).sum();
    let mut shares: Vec<(&str, u64, u64)> = spec
        .mix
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
            tiles,
            seed: 0,
            core_terrain: "core".to_owned(),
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

    /// Saves store only the seed, so a change here breaks them.
    #[test]
    fn layouts_never_change() {
        let map = generate(&spec(8, &[("a", 3), ("b", 3), ("c", 1)]), 1);
        let layout: Vec<&str> = map.values().map(String::as_str).collect();
        assert_eq!(layout, ["a", "b", "c", "b", "core", "b", "a", "a"]);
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
