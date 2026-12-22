//! Golden replays: fixed runs that must always end in the same state, on every
//! platform. The data next to them is a frozen copy, so that balance changes
//! don't matter here. A mismatch means the rules changed.
//!
//! To record one: `cargo run -p hex-sim -- record crates/core/tests/golden/data
//! <map> <seed> <choices> <actions> [runs] > crates/core/tests/golden/<name>.json`

use hex_core::{DataFiles, GameData, Replay, generate};

const GOLDEN: [(&str, &str); 4] = [
    ("short", include_str!("short.json")),
    ("long", include_str!("long.json")),
    ("small_map", include_str!("small_map.json")),
    ("third_run", include_str!("third_run.json")),
];

pub fn data() -> GameData {
    GameData::parse(DataFiles {
        economy: include_str!("data/economy.toml"),
        terrain: include_str!("data/terrain.toml"),
        buildings: include_str!("data/buildings.toml"),
        maps: include_str!("data/maps.toml"),
        upgrades: include_str!("data/upgrades.toml"),
        costs: include_str!("data/costs.toml"),
        tables: include_str!("data/tables.toml"),
    })
    .unwrap()
}

pub fn check_replays() {
    let data = data();
    for (name, text) in GOLDEN {
        let replay = Replay::from_json(text).unwrap();
        // Playing doesn't generate the map, so check that here.
        let layout = generate(&data.maps[&replay.map], replay.seed);
        assert_eq!(layout, replay.layout, "{name}");
        let game = replay.play(data.clone()).unwrap();
        assert!(replay.matches(&game), "{name}: {}", game.state_hash());
    }
}
