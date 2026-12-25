use std::path::Path;

use hex_core::GameData;
use hex_sim::bots::{DAY, HOUR, Plan, Presence, Sailing, Style, play};

fn data() -> GameData {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../core/tests/golden/data");
    hex_sim::load_data(&dir).unwrap()
}

#[test]
fn the_report_is_always_the_same() {
    let data = data();
    let [first, second] = [(); 2].map(|()| hex_sim::report::write(&data, "first", HOUR));
    assert_eq!(first.text, second.text);
    // One line for each target in DESIGN.md, and the one for the first run.
    let targets = first.text.split("## Targets").nth(1).unwrap();
    assert_eq!(targets.lines().filter(|l| l.starts_with("| ")).count(), 16);

    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"));
    first.write_parquet(folder).unwrap();
    for file in ["samples.parquet", "events.parquet"] {
        let bytes = std::fs::read(folder.join(file)).unwrap();
        assert!(bytes.starts_with(b"PAR1") && bytes.ends_with(b"PAR1"));
    }
}

#[test]
fn a_casual_player_only_buys_during_visits() {
    let plan = Plan {
        style: Style::Planner { storage: 0.5 },
        buys_levels: false,
        presence: Presence::ThreeVisits,
        sailing: Sailing::Never,
        ticks: DAY,
    };
    let log = play(&data(), "first", plan);
    let mut hours: Vec<u64> = log.events.iter().map(|e| e.tick / HOUR).collect();
    hours.dedup();
    assert_eq!(hours, [0, 12, 17]);
    assert_eq!(log.visits.len(), 2);
}

/// Higher levels of a warehouse need metal.
#[test]
fn nobody_waits_for_something_that_never_comes() {
    let mut data = data();
    data.buildings.get_mut("mine").unwrap().terrain.clear();
    let plan = Plan {
        style: Style::Planner { storage: 8.0 },
        buys_levels: false,
        presence: Presence::Always,
        sailing: Sailing::Never,
        ticks: 6 * HOUR,
    };
    let log = play(&data, "first", plan);
    let last = log.events.last().unwrap().tick;
    assert!(last > 5 * HOUR || log.stuck.is_some(), "waits since {last}");
}

#[test]
fn sailing_starts_a_new_run() {
    let plan = Plan {
        style: Style::Careless { choices: 1 },
        buys_levels: false,
        presence: Presence::Always,
        sailing: Sailing::Every(HOUR),
        ticks: DAY / 2,
    };
    let log = play(&data(), "first", plan);
    let played: u64 = log.sailed.iter().map(|run| run.ticks).sum();
    assert!(played <= plan.ticks);
    assert!(log.sailed.iter().all(|r| r.ticks >= HOUR && r.relics > 0));
    let last = log.samples.last().unwrap();
    assert_eq!(last.run as usize, log.sailed.len() + 1);
}

#[test]
fn a_random_player_keeps_playing_until_it_can_sail() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let data = hex_sim::load_data(&dir).unwrap();
    let game = hex_sim::play_runs(&data, "first", 1, 1, 20, 2).unwrap();
    assert!(!game.view().ended);
}

#[test]
fn every_upgrade_is_measured() {
    let data = data();
    let text = hex_sim::value::write(&data, "first", HOUR / 6);
    let rows = text.lines().filter(|line| line.starts_with("| "));
    // And the header.
    assert_eq!(rows.count(), data.upgrades.len() + 1);
}

#[test]
fn upgrades_for_deep_runs_are_measured() {
    // The frozen data has none of them.
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let data = hex_sim::load_data(&dir).unwrap();
    let text = hex_sim::value::deep(&data, "first", HOUR / 6);
    for id in ["old_maps", "standard_plans", "parishes"] {
        assert!(text.contains(&data.upgrades[id].name), "{text}");
    }
}
