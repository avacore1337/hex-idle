use std::collections::BTreeSet;
use std::path::Path;

use hex_core::{Effect, Hex, generate, shore};

#[test]
fn loads_the_data_folder() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    hex_sim::load_data(&dir).unwrap();
}

#[test]
fn every_island_is_a_good_one() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let data = hex_sim::load_data(&dir).unwrap();
    let spec = &data.maps["first"];
    let seeds: BTreeSet<u32> = (spec.later_seeds.iter().copied())
        .chain([spec.seed])
        .collect();
    assert_eq!(
        seeds.len(),
        spec.later_seeds.len() + 1,
        "one is there twice"
    );
    for seed in seeds {
        assert_eq!(
            hex_sim::islands::problem(&data, "first", seed),
            None,
            "{seed}"
        );
    }
}

/// `web/art/recipes.mjs` lists them, so an island with a new kind of bend needs
/// another one there.
#[test]
fn there_is_a_picture_for_every_bank_and_beach() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let data = hex_sim::load_data(&root.join("data")).unwrap();
    let mut missing = BTreeSet::new();
    for spec in data.maps.values() {
        for &seed in spec.later_seeds.iter().chain([&spec.seed]) {
            let map = generate(spec, seed);
            for (&tile, terrain) in &map {
                let sides = shore(&data.terrain, &map, tile).unwrap_or_default();
                // The pack has no beach for a single side, and shallow water has
                // no banks.
                let is_plain = terrain == "shallows" || (terrain == "ocean" && sides.len() < 2);
                let sides: String = sides.iter().map(usize::to_string).collect();
                let picture = format!("bank-{terrain}-{sides}");
                let file = root.join(format!("web/src/art/{picture}.webp"));
                if !sides.is_empty() && !is_plain && !file.exists() {
                    missing.insert(picture);
                }
            }
        }
    }
    assert!(missing.is_empty(), "{missing:?}");
}

#[test]
fn the_nearest_ruins_behind_each_wall_can_be_seen_from_land_you_can_reach() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let data = hex_sim::load_data(&dir).unwrap();
    let spec = &data.maps["first"];
    for &seed in spec.later_seeds.iter().chain([&spec.seed]) {
        let map = generate(spec, seed);
        let mut home = BTreeSet::from([Hex::CENTRE]);
        let mut open = vec![Hex::CENTRE];
        while let Some(tile) = open.pop() {
            for next in tile.neighbours() {
                let is_land = map.get(&next).is_some_and(|t| !data.terrain[t].blocked);
                if is_land && home.insert(next) {
                    open.push(next);
                }
            }
        }
        for kind in ["ruins_across_river", "ruins_behind_peaks"] {
            let ruins = map.iter().filter(|(_, terrain)| *terrain == kind);
            let nearest = ruins.map(|(tile, _)| tile);
            let nearest = nearest.min_by_key(|t| t.distance(Hex::CENTRE)).unwrap();
            let sight = data.economy.sight;
            let is_seen = home.iter().any(|land| land.distance(*nearest) <= sight);
            assert!(is_seen, "{kind} at {nearest} on island {seed}");
        }
    }
}

/// With all upgrades. Plains are for the village, so they may have a few more.
#[test]
fn no_land_is_crowded_and_every_building_has_a_choice() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let data = hex_sim::load_data(&dir).unwrap();
    let mut places = BTreeSet::new();
    for (id, building) in &data.buildings {
        places.extend(building.terrain.iter().map(|land| (land, id)));
    }
    for upgrade in data.upgrades.values() {
        if let Effect::Terrain(more) = &upgrade.effect {
            let is_new = places.insert((&more.terrain, &more.building));
            assert!(is_new, "{} brings nothing new", upgrade.name);
        }
    }
    for land in data.terrain.keys() {
        let count = places.iter().filter(|(l, _)| *l == land).count();
        let most = if land == "plains" { 9 } else { 8 };
        assert!(count <= most, "{count} buildings on {land}");
    }
    for (id, building) in &data.buildings {
        let count = places.iter().filter(|(_, b)| *b == id).count();
        assert!(count >= 2 || building.bridge, "{id} has only one place");
    }
}

#[test]
fn names_a_missing_file() {
    let error = hex_sim::load_data(Path::new("no-such-folder")).unwrap_err();
    assert_eq!(error.file, "economy.toml");
    assert!(error.problem.contains("can't read"), "{error}");
}
