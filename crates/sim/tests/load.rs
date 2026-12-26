use std::collections::BTreeSet;
use std::path::Path;

use hex_core::Effect;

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
