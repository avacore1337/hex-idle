//! How much time each upgrade saves, at the moment you can first afford it.

use std::collections::BTreeMap;
use std::fmt::Write;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use hex_core::{Action, Amount, Cheat, Effect, Game, GameData, Hex, Upgrade};

use crate::bots::{HOUR, Log, MINUTE, Plan, Presence, Sailing, Sample, Style, play_from};

type Levels = BTreeMap<String, u16>;

/// Players who value storage differently, so that one odd choice of a single
/// player doesn't decide the result.
const PLAYERS: [f64; 5] = [0.2, 0.35, 0.5, 0.7, 1.0];
const FIRST_GOALS: [Goal; 3] = [Goal::Core(3), Goal::Core(4), Goal::Relics(15)];
/// From a run of an hour or so to a deep one.
const DEEP_GOALS: [Goal; 3] = [Goal::Relics(10), Goal::Relics(30), Goal::Relics(60)];
/// Somebody who is about to buy their first upgrade for deep runs has bought
/// everything that costs less than this.
const DEEP_PRICE: u32 = 10;

/// When each goal was reached, on average. Never counts as the whole time.
type Times = [f64; 3];

#[derive(Clone, Copy)]
enum Goal {
    Core(u16),
    Relics(u32),
}

impl Goal {
    fn name(self) -> String {
        match self {
            Goal::Core(level) => format!("Core level {level}"),
            Goal::Relics(relics) => format!("{relics} relics"),
        }
    }

    fn is_reached(self, sample: &Sample) -> bool {
        match self {
            Goal::Core(level) => sample.core_level >= level,
            Goal::Relics(relics) => sample.relics >= relics,
        }
    }
}

/// # Panics
///
/// If the map doesn't exist.
pub fn write(data: &GameData, map: &str, ticks: u64) -> String {
    let mut upgrades: Vec<(&String, u32)> = data
        .upgrades
        .iter()
        .map(|(id, upgrade)| (id, upgrade.costs[0]))
        .collect();
    // From the middle outwards, and the cheapest first.
    let steps = |id: &str| data.upgrades[id].at.distance(Hex::CENTRE);
    upgrades.sort_by_key(|(id, cost)| (steps(id), *cost, *id));

    let mut cases = Vec::new();
    for (id, cost) in &upgrades {
        let before = bought_before(data, id, *cost);
        let mut after = before.clone();
        after.insert((*id).clone(), 1);
        cases.push(before);
        cases.push(after);
    }
    let times = measure(data, map, &cases, ticks, FIRST_GOALS);

    let mut out = String::from("# What each upgrade is worth\n\n");
    // Writing to a string can't fail.
    let _ = write!(
        out,
        "Written by `cargo run --release -p hex-sim -- upgrades`; don't edit it. For each upgrade, bots start a run with everything that is cheaper, once without it and once with its first level. The numbers show how much sooner they reach a goal, as an average of {} players. Differences of a few percent can be chance. The bots don't see what a market is good for, so its upgrades show nothing. They play for at most {} hours.\n\n| Steps out | Upgrade | Price | Spent before |",
        PLAYERS.len(),
        ticks / HOUR
    );
    for goal in FIRST_GOALS {
        let _ = write!(out, " {} |", goal.name());
    }
    out.push_str("\n|---|---|---|---|---|---|---|\n");
    for (index, (id, cost)) in upgrades.iter().enumerate() {
        let (before, after) = (times[2 * index], times[2 * index + 1]);
        let _ = write!(
            out,
            "| {} | {} | {cost}{} | {} |",
            steps(id),
            data.upgrades[*id].name,
            match data.upgrades[*id].gold_cost(0) {
                Amount::ZERO => String::new(),
                gold => format!(" and {gold} gold"),
            },
            spent(data, &cases[2 * index])
        );
        for (before, after) in before.iter().zip(after) {
            let _ = write!(out, " {} |", saved(*before, after, ticks as f64));
        }
        out.push('\n');
    }
    out
}

/// What the upgrades that make prices grow more slowly do for short and for
/// long runs.
///
/// # Panics
///
/// If the map doesn't exist.
pub fn deep(data: &GameData, map: &str, limit: u64) -> String {
    let slows = |upgrade: &Upgrade| {
        matches!(
            upgrade.effect,
            Effect::CopyGrowth(_) | Effect::ClaimGrowth(_) | Effect::LevelGrowth(_)
        )
    };
    let slowing: Vec<&String> = data
        .upgrades
        .iter()
        .filter(|(_, upgrade)| slows(upgrade))
        .map(|(id, _)| id)
        .collect();
    let highest = |id: &String| u16::try_from(data.upgrades[id].costs.len()).unwrap_or(u16::MAX);

    // What they grow from is there from the start, and they themselves aren't.
    let mut before = Levels::new();
    for id in &slowing {
        for (other, level) in bought_before(data, id, DEEP_PRICE) {
            let most = before.entry(other).or_default();
            *most = level.max(*most);
        }
    }
    before.retain(|id, _| !slowing.contains(&id));
    let with = |ids: &[&String]| {
        let mut levels = before.clone();
        levels.extend(ids.iter().map(|&id| (id.clone(), highest(id))));
        levels
    };
    let mut names = vec!["None of them".to_owned()];
    let mut cases = vec![before.clone()];
    for &id in &slowing {
        let costs = &data.upgrades[id].costs;
        let price: u32 = costs.iter().sum();
        names.push(format!("{}, {price} relics", data.upgrades[id].name));
        cases.push(with(&[id]));
    }
    names.push("All of them".to_owned());
    cases.push(with(&slowing));
    let times = measure(data, map, &cases, limit, DEEP_GOALS);

    let mut out = String::from("# Upgrades for deep runs\n\n");
    // Writing to a string can't fail.
    let _ = write!(
        out,
        "Written by `cargo run --release -p hex-sim -- deep`; don't edit it. These upgrades make prices grow more slowly. Here each one has all of its levels, on top of everything that costs less than {DEEP_PRICE} relics and what they grow from ({} relics together). They should save little on the way to the first goal and more on the way to the last. The numbers show how much sooner the bots get there, as an average of {} players. Differences of a few percent can be chance. They play for at most {} hours.\n\n| With | ",
        spent(data, &before),
        PLAYERS.len(),
        limit / HOUR
    );
    for goal in DEEP_GOALS {
        let _ = write!(out, " {} |", goal.name());
    }
    out.push_str("\n|---|---|---|---|\n");
    for (index, (name, after)) in names.iter().zip(&times).enumerate() {
        let _ = write!(out, "| {name} |");
        for (before, after) in times[0].iter().zip(after) {
            let cell = if index == 0 {
                format!("{:.0} min", after / MINUTE as f64)
            } else {
                saved(*before, *after, limit as f64)
            };
            let _ = write!(out, " {cell} |");
        }
        out.push('\n');
    }
    out
}

fn saved(before: f64, after: f64, limit: f64) -> String {
    if before >= limit && after >= limit {
        return "not reached".to_owned();
    }
    let minutes = (before - after) / MINUTE as f64;
    let percent = (before - after) / before.max(1.0) * 100.0;
    format!(
        "{percent:.0}% ({minutes:.0} of {:.0} min)",
        before / MINUTE as f64
    )
}

/// Everything that costs less, and what it grows from.
fn bought_before(data: &GameData, id: &str, cost: u32) -> Levels {
    // Gold would only come from a second map.
    let costs_gold = |upgrade: &Upgrade| upgrade.gold_cost(0) > Amount::ZERO;
    let with_gold = costs_gold(&data.upgrades[id]);
    let mut levels = Levels::new();
    let mut next: Vec<&String> = data.upgrades[id].requires.iter().collect();
    while let Some(required) = next.pop() {
        levels.insert(required.clone(), 1);
        next.extend(&data.upgrades[required].requires);
    }
    loop {
        let level = |levels: &Levels, id: &String| levels.get(id).copied().unwrap_or(0);
        let cheaper = data.upgrades.iter().find(|(other, upgrade)| {
            let price = upgrade.costs.get(usize::from(level(&levels, other)));
            let open = upgrade.requires.iter().all(|r| level(&levels, r) > 0);
            let payable = with_gold || !costs_gold(upgrade);
            *other != id && open && payable && price.is_some_and(|&price| price < cost)
        });
        let Some((other, _)) = cheaper else {
            return levels;
        };
        *levels.entry(other.clone()).or_default() += 1;
    }
}

fn spent(data: &GameData, levels: &Levels) -> u32 {
    let price = |(id, &level): (&String, &u16)| -> u32 {
        data.upgrades[id].costs.iter().take(level.into()).sum()
    };
    levels.iter().map(price).sum()
}

/// A new run with these upgrades, after setting sail this often.
pub(crate) fn start(data: &GameData, map: &str, levels: &Levels, sails: u32) -> Game {
    let possible = "cheats and new runs are always possible";
    let seed = data.maps[map].seed;
    let mut game = Game::new(data.clone(), map, seed).expect("the map exists");
    let mut act = |action| {
        game.dispatch(action).expect(possible);
    };
    // Which counts for the upgrades that need a high core.
    let level = u16::try_from(data.economy.core_levels.len()).unwrap_or(u16::MAX);
    let cheat = Cheat::SetCoreLevel { level };
    act(Action::Cheat { cheat });
    let cheat = Cheat::SetSail;
    act(Action::Cheat { cheat });
    for _ in 1..sails {
        let map = map.to_owned();
        act(Action::StartRun { map });
        let cheat = Cheat::SetSail;
        act(Action::Cheat { cheat });
    }
    for (upgrade, &level) in levels {
        let upgrade = upgrade.clone();
        let cheat = Cheat::SetUpgrade { upgrade, level };
        act(Action::Cheat { cheat });
    }
    let map = map.to_owned();
    act(Action::StartRun { map });
    game
}

fn measure(
    data: &GameData,
    map: &str,
    cases: &[Levels],
    ticks: u64,
    goals: [Goal; 3],
) -> Vec<Times> {
    // Many upgrades are compared to the same start.
    let mut different: Vec<&Levels> = cases.iter().collect();
    different.sort();
    different.dedup();
    let next = AtomicUsize::new(0);
    let found: Mutex<BTreeMap<&Levels, Times>> = Mutex::default();
    let workers = thread::available_parallelism().map_or(4, usize::from);
    thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                while let Some(&levels) = different.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let times = average(data, &start(data, map, levels, 1), ticks, goals);
                    let mut found = found.lock().expect("no worker failed");
                    found.insert(levels, times);
                }
            });
        }
    });
    let found = found.into_inner().expect("no worker failed");
    cases.iter().map(|levels| found[levels]).collect()
}

fn average(data: &GameData, game: &Game, ticks: u64, goals: [Goal; 3]) -> Times {
    // The run ends when all of them are reached.
    let (mut core_level, mut relics) = (0, 0);
    for goal in goals {
        match goal {
            Goal::Core(level) => core_level = core_level.max(level),
            Goal::Relics(wanted) => relics = relics.max(wanted),
        }
    }
    let mut sum = Times::default();
    for storage in PLAYERS {
        let plan = Plan {
            style: Style::Planner { storage },
            buys_levels: false,
            presence: Presence::Always,
            sailing: Sailing::Until { core_level, relics },
            ticks,
        };
        let log = play_from(data, game.clone(), plan);
        for (sum, goal) in sum.iter_mut().zip(goals) {
            *sum += time(&log, goal, ticks) / PLAYERS.len() as f64;
        }
    }
    sum
}

fn time(log: &Log, goal: Goal, limit: u64) -> f64 {
    let reached = log.samples.iter().find(|sample| goal.is_reached(sample));
    reached.map_or(limit, |sample| sample.tick) as f64
}
