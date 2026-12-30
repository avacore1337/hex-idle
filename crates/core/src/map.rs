//! Map generation. The same spec and seed always give the same map.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::{Deref, DerefMut};
use std::sync::Arc;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::island::deal;
use crate::{Hex, MapSpec, River};

/// The terrain id of every tile.
pub type Map = BTreeMap<Hex, String>;

/// A map that copies of a game share, because it is big and hardly ever changes.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct SharedMap(Arc<Map>);

impl From<Map> for SharedMap {
    fn from(map: Map) -> SharedMap {
        SharedMap(Arc::new(map))
    }
}

impl Deref for SharedMap {
    type Target = Map;

    fn deref(&self) -> &Map {
        &self.0
    }
}

impl DerefMut for SharedMap {
    fn deref_mut(&mut self) -> &mut Map {
        Arc::make_mut(&mut self.0)
    }
}

impl Serialize for SharedMap {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.0.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for SharedMap {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<SharedMap, D::Error> {
        Map::deserialize(deserializer).map(SharedMap::from)
    }
}

pub fn generate(spec: &MapSpec, seed: u32) -> Map {
    let mut map = match spec.walls.is_empty() {
        true => scatter(spec, seed),
        false => deal(spec, seed).expect("the data was checked for room"),
    };
    if let Some(sea) = &spec.sea {
        let coast: BTreeSet<Hex> = map.keys().flat_map(|tile| tile.neighbours()).collect();
        for tile in coast {
            map.entry(tile).or_insert_with(|| sea.clone());
        }
    }
    map
}

/// Land where only chance decides what is where.
fn scatter(spec: &MapSpec, seed: u32) -> Map {
    let mut terrain = vec![spec.core_terrain.as_str()];
    terrain.extend(spec.rings.iter().flatten().map(String::as_str));
    let mut random = share_out(&spec.mix, usize::from(spec.tiles) - terrain.len());
    shuffle(&mut random, &mut u64::from(seed));
    terrain.extend(random);
    let mut map: Map = positions(terrain.len())
        .into_iter()
        .zip(terrain.into_iter().map(str::to_owned))
        .collect();
    map.extend(spec.fixed.clone());
    if let Some(river) = &spec.river {
        add_river(&mut map, spec, river, seed);
    }
    map
}

fn add_river(map: &mut Map, spec: &MapSpec, river: &River, seed: u32) {
    // Not the numbers that shuffled the land, or the two would be related.
    let mut random = u64::from(seed) ^ 0x5249_5645_5200_0000;
    let Some(course) = river_course(spec, river, &mut random) else {
        return;
    };
    for &tile in &course {
        map.insert(tile, river.terrain.clone());
    }
    let near = connected(map, &course.iter().copied().collect());
    let mut banks: Vec<Hex> = near
        .into_iter()
        .filter(|&tile| is_free(spec, tile))
        .filter(|tile| tile.neighbours().iter().any(|next| course.contains(next)))
        .collect();
    shuffle(&mut banks, &mut random);
    for tile in banks.into_iter().take(river.shallow_banks.into()) {
        map.insert(tile, river.shallows.clone());
    }
}

/// Whether only chance decides what is here.
fn is_free(spec: &MapSpec, tile: Hex) -> bool {
    let rings = u32::try_from(spec.rings.len()).unwrap_or(u32::MAX);
    tile.distance(Hex::CENTRE) > rings
        && !spec.fixed.contains_key(&tile)
        && !spec.start.contains(&tile)
}

/// Every tile that can be reached from the core without crossing these.
pub(crate) fn connected(map: &Map, without: &BTreeSet<Hex>) -> BTreeSet<Hex> {
    let mut reached = BTreeSet::from([Hex::CENTRE]);
    let mut queue = vec![Hex::CENTRE];
    while let Some(hex) = queue.pop() {
        for next in hex.neighbours() {
            if map.contains_key(&next) && !without.contains(&next) && reached.insert(next) {
                queue.push(next);
            }
        }
    }
    reached
}

/// A turn of 60 degrees around the core.
fn turn(hex: Hex, times: usize) -> Hex {
    (0..times).fold(hex, |Hex { q, r }, _| Hex { q: -r, r: q + r })
}

/// The tiles of the river, from one coast to the other. `None` if there is no
/// room for one, which doesn't depend on the random numbers.
pub(crate) fn river_course(spec: &MapSpec, river: &River, random: &mut u64) -> Option<Vec<Hex>> {
    // Everything here is turned so that the river flows from north to south,
    // with the side it cuts off in the east. Then `q` says how far east it is.
    let turns = (0..6).max_by_key(|&times| turn(river.beyond, times).q)?;
    let back = (6 - turns) % 6;
    let land: BTreeSet<Hex> = positions(spec.tiles.into())
        .into_iter()
        .map(|tile| turn(tile, turns))
        .collect();
    let nearest = i32::try_from(river.distance).ok()?;
    let mut course = Course {
        land,
        spec,
        back,
        nearest,
        random,
        tiles: Vec::new(),
    };
    let mut starts: Vec<Hex> = (nearest..=nearest + 1)
        .filter_map(|q| course.land.iter().filter(|t| t.q == q).min_by_key(|t| t.r))
        .copied()
        .collect();
    shuffle(&mut starts, course.random);
    let found = starts.into_iter().any(|start| course.flow(start, 0));
    found.then(|| course.tiles.iter().map(|&t| turn(t, back)).collect())
}

struct Course<'a> {
    land: BTreeSet<Hex>,
    spec: &'a MapSpec,
    /// How to turn a tile to its place on the map.
    back: usize,
    nearest: i32,
    random: &'a mut u64,
    tiles: Vec<Hex>,
}

impl Course<'_> {
    /// Goes on from here to the coast, and turns back where that is impossible.
    /// `sideways` is how the last step moved: 1 to the east, -1 to the west.
    fn flow(&mut self, here: Hex, sideways: i32) -> bool {
        let in_reach = (self.nearest..=self.nearest + 1).contains(&here.q);
        if !in_reach || !self.land.contains(&here) || !is_free(self.spec, turn(here, self.back)) {
            return false;
        }
        self.tiles.push(here);
        let south = Hex {
            q: here.q,
            r: here.r + 1,
        };
        if !self.land.contains(&south) {
            let nearest = self.tiles.iter().map(|t| t.distance(Hex::CENTRE)).min();
            if nearest == u32::try_from(self.nearest).ok() {
                return true;
            }
        } else {
            let mut steps = vec![(south, 0)];
            // Two bends in a row would only make the river wider.
            if sideways == 0 {
                steps.push((
                    Hex {
                        q: here.q + 1,
                        ..here
                    },
                    1,
                ));
                steps.push((
                    Hex {
                        q: here.q - 1,
                        ..south
                    },
                    -1,
                ));
            }
            shuffle(&mut steps, self.random);
            if steps
                .into_iter()
                .any(|(next, sideways)| self.flow(next, sideways))
            {
                return true;
            }
        }
        self.tiles.pop();
        false
    }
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
pub(crate) fn share_out(mix: &BTreeMap<String, u16>, tiles: usize) -> Vec<&str> {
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
pub(crate) fn shuffle<T>(items: &mut [T], state: &mut u64) {
    let mut unswapped = items.len();
    for bound in (2..=items.len() as u64).rev() {
        let pick = next_random(state) % bound;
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
            later_seeds: Vec::new(),
            river: None,
            walls: Vec::new(),
            places: Vec::new(),
            banks: None,
            sea: None,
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
    fn a_river_cuts_one_side_off() {
        let mut courses = BTreeSet::new();
        // Towards every side, for many seeds.
        for beyond in positions(127).into_iter().skip(91) {
            for seed in 0..60 {
                let mut spec = spec(127, &[("a", 1), ("b", 1)]);
                spec.rings = vec![vec!["ring".to_owned(); 6], vec!["ring".to_owned(); 12]];
                let ruins = [Hex { q: 3, r: -3 }, Hex { q: -4, r: 3 }, Hex { q: 1, r: 4 }];
                spec.fixed = ruins.map(|tile| (tile, "ruins".to_owned())).into();
                spec.sea = Some("sea".to_owned());
                spec.river = Some(River {
                    terrain: "river".to_owned(),
                    distance: 3,
                    beyond,
                    shallows: "shallows".to_owned(),
                    shallow_banks: 4,
                });
                let map = generate(&spec, seed);
                let of = |id: &str| -> BTreeSet<Hex> {
                    map.iter()
                        .filter(|(_, t)| *t == id)
                        .map(|(&hex, _)| hex)
                        .collect()
                };
                let (river, sea) = (of("river"), of("sea"));
                assert_eq!(map.len(), 169);
                assert_eq!(sea.len(), 42);
                let counts = counts(&map);
                assert_eq!((counts["ring"], counts["ruins"]), (18, 3));
                assert_eq!(counts["shallows"], 4);
                let nearest = river.iter().map(|t| t.distance(Hex::CENTRE)).min();
                assert_eq!(nearest, Some(3));

                // One line from sea to sea: every tile has two neighbours.
                let links = |tile: Hex, others: &BTreeSet<Hex>| {
                    tile.neighbours()
                        .iter()
                        .filter(|n| others.contains(n))
                        .count()
                };
                let ends: Vec<&Hex> = river.iter().filter(|t| links(**t, &river) == 1).collect();
                assert_eq!(ends.len(), 2);
                assert!(ends.iter().all(|end| links(**end, &sea) > 0));
                assert!(river.iter().all(|t| links(*t, &river) <= 2));

                // Two pieces of land, and nothing else is cut off.
                let water: BTreeSet<Hex> = river.union(&sea).copied().collect();
                let near = connected(&map, &water);
                let far: BTreeSet<Hex> = map
                    .keys()
                    .filter(|tile| !water.contains(tile) && !near.contains(tile))
                    .copied()
                    .collect();
                assert!((11..=26).contains(&far.len()), "{} tiles", far.len());
                assert!(near.is_superset(&of("ring")) && near.is_superset(&of("shallows")));
                assert!(far.contains(&beyond));
                let first = *far.first().unwrap();
                let mut reached = BTreeSet::from([first]);
                let mut queue = vec![first];
                while let Some(hex) = queue.pop() {
                    let next = hex.neighbours().into_iter().filter(|n| far.contains(n));
                    queue.extend(next.filter(|n| reached.insert(*n)));
                }
                assert_eq!(reached, far);
                courses.insert(river);
            }
        }
        assert!(courses.len() > 100, "{} courses", courses.len());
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
