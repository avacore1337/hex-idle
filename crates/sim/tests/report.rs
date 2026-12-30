use std::path::Path;

use hex_core::GameData;
use hex_sim::bots::{DAY, HOUR, Habits, Log, MINUTE, Plan, Presence, Sailing, Style, play};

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

/// Two days in one run.
fn comes_and_goes(habits: Habits) -> Log {
    let plan = Plan {
        style: Style::Planner { storage: 0.5 },
        buys_levels: false,
        presence: Presence::Sometimes(habits),
        sailing: Sailing::Never,
        ticks: 2 * DAY,
    };
    play(&data(), "first", plan)
}

#[test]
fn whoever_comes_and_goes_only_buys_while_there_and_sleeps_at_night() {
    for habits in [Habits::SEMI_IDLE, Habits::LOOKS_IN] {
        let log = comes_and_goes(habits);
        let is_there = |tick| {
            let mut sessions = log.sessions.iter();
            sessions.any(|s| (s.from..=s.until).contains(&tick))
        };
        assert!(log.events.iter().all(|event| is_there(event.tick)));
        let bought: usize = log.sessions.iter().map(|s| s.purchases).sum();
        assert_eq!(bought, log.events.len());

        let time = |tick| (habits.begins_at + tick) % DAY;
        for session in &log.sessions {
            assert!(time(session.from) >= 7 * HOUR, "{session:?}");
            // At most the last click is after going to bed.
            let until = session.from + (23 * HOUR - time(session.from));
            assert!(session.until <= until + MINUTE, "{session:?}");
            assert!(session.until - session.from <= habits.longest_session + MINUTE);
        }
        let breaks = log.breaks();
        assert!(breaks.iter().all(|&length| length >= habits.shortest_break));
        let nights = log.sessions.windows(2);
        let nights = nights.filter(|pair| time(pair[1].from) < time(pair[0].from));
        assert_eq!(nights.count(), 2);
        assert!(log.share_present() > 0.0 && log.share_present() < 1.0);
    }
}

#[test]
fn breaks_get_longer_as_income_flattens() {
    let log = comes_and_goes(Habits::LOOKS_IN);
    let longest_at = |day: u64| {
        let pairs = log.sessions.windows(2);
        let breaks = pairs.map(|pair| (pair[0].until, pair[1].from - pair[0].until));
        let awake = breaks.filter(|(at, length)| at / DAY == day && *length < 8 * HOUR);
        awake.map(|(_, length)| length).max().unwrap_or(0)
    };
    assert_eq!(
        log.breaks().iter().min(),
        Some(&Habits::LOOKS_IN.shortest_break)
    );
    assert!(longest_at(1) > longest_at(0), "{:?}", log.sessions);
    // And the first session of a run is the longest.
    let lengths = log.sessions.iter().map(|s| s.until - s.from);
    assert_eq!(lengths.max(), Some(log.sessions[0].until));
}

#[test]
fn someone_always_there_has_no_sessions() {
    let plan = Plan {
        style: Style::Planner { storage: 0.5 },
        buys_levels: false,
        presence: Presence::Always,
        sailing: Sailing::Never,
        ticks: HOUR,
    };
    let log = play(&data(), "first", plan);
    assert!(log.sessions.is_empty() && log.breaks().is_empty());
    assert_eq!(log.share_present(), 1.0);
    assert_eq!(log.sessions_per_day(), None);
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
