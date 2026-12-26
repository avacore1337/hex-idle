//! Which layouts of a map are good enough to play on.

use std::collections::{BTreeMap, BTreeSet};

use hex_core::{GameData, Hex, Map, generate};

/// How many steps more than in a straight line the way to the nearest ruins may
/// take.
const DETOUR: u32 = 2;
/// The part of the land that would have to be something else to make the east
/// like the west, in percent.
const LEAST_DIFFERENT: usize = 22;

/// What is wrong with this layout. `None` if it is a good one.
///
/// # Panics
///
/// If the map doesn't exist.
pub fn problem(data: &GameData, id: &str, seed: u32) -> Option<&'static str> {
    let map = generate(&data.maps[id], seed);
    let ruins: Vec<Hex> = map
        .iter()
        .filter(|(_, terrain)| data.terrain[*terrain].ruins.is_some())
        .map(|(tile, _)| *tile)
        .collect();
    let too_near = |a: &Hex| ruins.iter().any(|b| a != b && a.distance(*b) < 2);
    if ruins.iter().any(too_near) {
        return Some("two ruins are next to each other");
    }
    let steps = steps(data, &map);
    // The first ones have to be easy to get to. Those behind the river and the
    // mountains are for later.
    let mut near = ruins.clone();
    near.retain(|tile| steps.contains_key(tile));
    near.sort_by_key(|tile| tile.distance(Hex::CENTRE));
    let is_far = |tile: &Hex| {
        let straight = tile.distance(Hex::CENTRE);
        steps[tile] > straight + DETOUR
    };
    if near.iter().take(2).any(is_far) {
        return Some("the first ruins are hard to reach");
    }
    (difference(&map, &steps) < LEAST_DIFFERENT).then_some("east and west are alike")
}

/// The first `count` good layouts, from seed 1 on.
pub fn good(data: &GameData, id: &str, count: usize) -> Vec<u32> {
    (1..)
        .filter(|&seed| problem(data, id, seed).is_none())
        .take(count)
        .collect()
}

/// To all land that can be reached without crossing water or peaks.
fn steps(data: &GameData, map: &Map) -> BTreeMap<Hex, u32> {
    let open = |hex: &Hex| map.get(hex).is_some_and(|t| !data.terrain[t].blocked);
    let mut steps = BTreeMap::from([(Hex::CENTRE, 0)]);
    let mut edge = BTreeSet::from([Hex::CENTRE]);
    for step in 1.. {
        let next = edge.iter().flat_map(|hex| hex.neighbours());
        edge = next.filter(|n| open(n) && !steps.contains_key(n)).collect();
        if edge.is_empty() {
            break;
        }
        steps.extend(edge.iter().map(|&hex| (hex, step)));
    }
    steps
}

/// How much the east and the west differ, up to 7 steps away, in percent.
fn difference(map: &Map, home: &BTreeMap<Hex, u32>) -> usize {
    let mut counts: BTreeMap<&str, [usize; 2]> = BTreeMap::new();
    for tile in home.keys().filter(|t| t.distance(Hex::CENTRE) <= 7) {
        // Twice as far to the right as the middle.
        let across = 2 * tile.q + tile.r;
        if across != 0 {
            counts.entry(&map[tile]).or_default()[usize::from(across > 0)] += 1;
        }
    }
    let all: usize = counts.values().flatten().sum();
    let moved: usize = counts.values().map(|[a, b]| a.abs_diff(*b)).sum();
    moved * 100 / all.max(1)
}
