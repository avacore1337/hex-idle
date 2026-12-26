//! An island cut into parts by rivers and mountain ranges that are always in the
//! same place. The land in between is dealt out anew for each seed, distance by
//! distance, so that every island has the same at each distance.

use std::collections::{BTreeMap, BTreeSet};

use crate::map::{Map, connected, positions, share_out, shuffle};
use crate::{Hex, MapSpec};

/// How far from land on the side of the core a place can be `in_sight`. Not more
/// than `sight` in economy.toml.
const IN_SIGHT: u32 = 2;

/// `None` if there is no room for a place on its ring. Whether there is doesn't
/// depend on the seed.
pub(crate) fn deal(spec: &MapSpec, seed: u32) -> Option<Map> {
    let mut random = u64::from(seed) ^ 0x4953_4C41_4E44_0000;
    let tiles = positions(spec.tiles.into());
    let fixed = std::iter::once(&spec.core_terrain).chain(spec.rings.iter().flatten());
    let mut map: Map = tiles.iter().copied().zip(fixed.cloned()).collect();
    for wall in &spec.walls {
        map.extend(wall.course.iter().map(|&tile| (tile, wall.terrain.clone())));
    }

    // Each free tile by the wall that it is behind, and by its distance.
    let mut free: BTreeMap<(Option<&str>, u32), Vec<Hex>> = BTreeMap::new();
    let parts = behind(spec);
    let home: Vec<Hex> = parts
        .iter()
        .filter(|(_, wall)| wall.is_none())
        .map(|(tile, _)| *tile)
        .collect();
    for (tile, wall) in parts {
        if !map.contains_key(&tile) {
            let part = (wall, tile.distance(Hex::CENTRE));
            free.entry(part).or_default().push(tile);
        }
    }
    let mut placed: BTreeSet<Hex> = BTreeSet::new();
    for ((wall, distance), mut tiles) in free {
        shuffle(&mut tiles, &mut random);
        let places = spec.places.iter();
        for place in places.filter(|p| p.distance == distance && p.beyond.as_deref() == wall) {
            // Two next to each other would be one place with twice as much.
            let is_alone = |tile: &Hex| !tile.neighbours().iter().any(|n| placed.contains(n));
            let fits = |tile: &Hex| {
                !place.in_sight || home.iter().any(|land| land.distance(*tile) <= IN_SIGHT)
            };
            let index = (tiles.iter().position(|tile| fits(tile) && is_alone(tile)))
                .or_else(|| tiles.iter().position(fits))?;
            let tile = tiles.remove(index);
            placed.insert(tile);
            map.insert(tile, place.terrain.clone());
        }
        let land = share_out(&spec.mix, tiles.len());
        map.extend(tiles.into_iter().zip(land.into_iter().map(str::to_owned)));
    }

    if let Some(banks) = &spec.banks {
        let near = |tile: &Hex| {
            let mut near = tile.neighbours().into_iter();
            near.any(|n| map.get(&n) == Some(&banks.along))
        };
        let rings = u32::try_from(spec.rings.len()).unwrap_or(u32::MAX);
        let is_free = |tile: &Hex| tile.distance(Hex::CENTRE) > rings && !placed.contains(tile);
        let mut shore: Vec<Hex> = home
            .into_iter()
            .filter(|tile| is_free(tile) && near(tile))
            .collect();
        shuffle(&mut shore, &mut random);
        for tile in shore.into_iter().take(banks.tiles.into()) {
            map.insert(tile, banks.terrain.clone());
        }
    }
    // Every place must have found its own tile.
    (placed.len() == spec.places.len()).then_some(map)
}

/// All land, with the terrain of the wall that cuts it off. `None` for what can
/// be reached from the core without crossing one.
pub(crate) fn behind(spec: &MapSpec) -> BTreeMap<Hex, Option<&str>> {
    let all = positions(spec.tiles.into());
    let everything: Map = all.iter().map(|&t| (t, String::new())).collect();
    let walls = || spec.walls.iter();
    let blocked: BTreeSet<Hex> = walls().flat_map(|wall| &wall.course).copied().collect();
    let home = connected(&everything, &blocked);
    let land = all.into_iter().filter(|tile| !blocked.contains(tile));
    land.map(|tile| {
        if home.contains(&tile) {
            return (tile, None);
        }
        // Behind the one wall without which it could be reached.
        let wall = walls().find(|wall| {
            let mut others = blocked.clone();
            others.retain(|tile| !wall.course.contains(tile));
            connected(&everything, &others).contains(&tile)
        });
        (tile, wall.map(|wall| wall.terrain.as_str()))
    })
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Banks, Place, Wall};

    /// Three steps in every direction, with a river in the south and peaks in
    /// the north.
    fn spec() -> MapSpec {
        let row = |r: i32, terrain: &str| Wall {
            terrain: terrain.to_owned(),
            course: positions(61).into_iter().filter(|t| t.r == r).collect(),
        };
        let place = |distance, beyond: Option<&str>| Place {
            terrain: "ruins".to_owned(),
            distance,
            beyond: beyond.map(str::to_owned),
            in_sight: false,
        };
        MapSpec {
            name: None,
            tiles: 61,
            seed: 0,
            later_seeds: vec![1, 2],
            core_terrain: "core".to_owned(),
            rings: vec![vec!["ring".to_owned(); 6]],
            fixed: BTreeMap::new(),
            start: BTreeSet::new(),
            river: None,
            walls: vec![row(2, "river"), row(-3, "peaks")],
            places: vec![
                place(3, None),
                place(4, None),
                place(4, Some("river")),
                place(4, Some("peaks")),
            ],
            banks: Some(Banks {
                along: "river".to_owned(),
                terrain: "shallows".to_owned(),
                tiles: 2,
            }),
            sea: None,
            mix: BTreeMap::from([("a".to_owned(), 1), ("b".to_owned(), 1)]),
        }
    }

    #[test]
    fn walls_cut_the_island_into_parts() {
        let spec = spec();
        let parts = behind(&spec);
        for (tile, wall) in &parts {
            let expected = match tile.r {
                3.. => Some("river"),
                ..=-4 => Some("peaks"),
                _ => None,
            };
            assert_eq!(*wall, expected, "{tile}");
        }
        assert!(!parts.contains_key(&Hex { q: 0, r: 2 }));
    }

    #[test]
    fn every_island_has_the_same_at_each_distance() {
        let spec = spec();
        let counts = |seed| {
            let map = deal(&spec, seed).unwrap();
            assert_eq!(map.len(), 61);
            let mut counts: BTreeMap<(Option<&str>, u32, String), usize> = BTreeMap::new();
            for (tile, wall) in behind(&spec) {
                let mut terrain = map[&tile].clone();
                // The banks replace land wherever they are.
                if terrain == "shallows" {
                    continue;
                }
                if terrain != "ruins" {
                    "land".clone_into(&mut terrain);
                }
                let place = (wall, tile.distance(Hex::CENTRE), terrain);
                *counts.entry(place).or_default() += 1;
            }
            let shallows = map.values().filter(|t| *t == "shallows").count();
            assert_eq!(shallows, 2);
            counts.retain(|(_, _, terrain), _| terrain == "ruins");
            (counts, map)
        };
        let (first, map) = counts(0);
        assert_eq!(first.len(), 4);
        let mut maps = BTreeSet::from([map]);
        for seed in 1..50 {
            let (found, map) = counts(seed);
            assert_eq!(found, first);
            maps.insert(map);
        }
        assert_eq!(maps.len(), 50);
    }

    #[test]
    fn the_mix_is_exact_on_every_ring() {
        let mut spec = spec();
        spec.banks = None;
        spec.places.clear();
        for seed in 0..20 {
            let map = deal(&spec, seed).unwrap();
            for distance in 2..=4 {
                let home = behind(&spec).into_iter();
                let ring = home.filter(|(t, w)| w.is_none() && t.distance(Hex::CENTRE) == distance);
                let land: Vec<&String> = ring.map(|(tile, _)| &map[&tile]).collect();
                let a = land.iter().filter(|id| id.as_str() == "a").count();
                assert!(a.abs_diff(land.len() - a) <= 1);
            }
        }
    }

    #[test]
    fn a_place_can_be_in_sight_from_the_side_of_the_core() {
        let mut spec = spec();
        spec.places[2].in_sight = true;
        spec.places[2].terrain = "bank".to_owned();
        for seed in 0..50 {
            let map = deal(&spec, seed).unwrap();
            let bank = map.iter().find(|(_, terrain)| *terrain == "bank").unwrap();
            assert_eq!(bank.0.r, 3, "seed {seed}");
        }
    }

    #[test]
    fn there_must_be_room_for_every_place() {
        let mut spec = spec();
        // Peaks cut off nothing that is this near.
        spec.places[3].distance = 2;
        assert_eq!(deal(&spec, 0), None);
    }
}
