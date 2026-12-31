//! The power of each upgrade: how much sooner somebody who plans well has the
//! same relics with one more level of it, on several islands.
//!
//! `power <relics> <hours> [islands] [look] [quick|deep] [tries] [upgrades]`: what
//! was spent at the shrine before, how long the run is without any more, on how
//! many islands, the minutes between two looks at the game, what was bought
//! first, how many plans to try before each step, and which upgrades to measure,
//! with commas between them, or all. Uses `data` in the current folder.
mod baskets;
use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use hex_core::{Action, Game, GameData, Waited};
use hex_sim::bots::{HOUR, MINUTE, Taste, quick_plan};
use hex_sim::search::{Rules, discover, start};

type Levels = Vec<(&'static str, u16)>;

/// An upgrade and what it costs, or nothing.
struct Case {
    name: String,
    cost: u32,
    levels: Levels,
}

/// What could be bought next, of those in `only` if there are any.
fn cases(data: &GameData, have: &Levels, only: &[&str]) -> Vec<Case> {
    let level = |id: &str| have.iter().find(|h| h.0 == id).map_or(0, |h| h.1);
    let mut cases = vec![Case {
        name: "nothing".to_owned(),
        cost: 0,
        levels: have.clone(),
    }];
    for (id, upgrade) in &data.upgrades {
        let now = level(id);
        let Some(&cost) = upgrade.costs.get(usize::from(now)) else {
            continue;
        };
        let is_left_out = !only.is_empty() && !only.contains(&id.as_str());
        if is_left_out || upgrade.requires.iter().any(|id| level(id) == 0) {
            continue;
        }
        let mut levels = have.clone();
        levels.retain(|(other, _)| other != id);
        levels.push((Box::leak(id.clone().into_boxed_str()), now + 1));
        cases.push(Case {
            name: format!("{} {}", upgrade.name, now + 1),
            cost,
            levels,
        });
    }
    cases
}

/// The same plan, and between its two parts the way to all ruins that a patient
/// player goes for. A bridge, the land behind it and ruins only pay together, so
/// a search that makes small changes hardly ever finds the way there.
fn with_ruins(
    data: &GameData,
    start: &Game,
    first: &[Action],
    rest: &[Action],
    end: u64,
) -> Vec<Action> {
    let mut game = start.clone();
    let mut plan = Vec::new();
    for action in first {
        let bought = game.buy_when_possible(action, 0, 1, end);
        if matches!(bought, Ok(Waited::Bought)) {
            plan.push(action.clone());
        }
    }
    let patient = Taste {
        least_patience: 24.0 * 3600.0,
        ..Taste::SHARP
    };
    let mut way = quick_plan(data, &game, 0.02, patient, end);
    let is_ruins = |action: &Action| matches!(action, Action::ClaimRuins { .. });
    way.truncate(way.iter().rposition(is_ruins).map_or(0, |last| last + 1));
    way.retain(|action| match action {
        Action::Build { building, .. } => data.buildings[building].bridge,
        Action::Claim { .. } | Action::ClaimRuins { .. } => true,
        _ => false,
    });
    plan.extend(way);
    plan.extend_from_slice(rest);
    plan
}

fn main() {
    let data = hex_sim::load_data(Path::new("data")).unwrap();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let number = |i: usize, default: f64| args.get(i).map_or(default, |a| a.parse().unwrap());
    let (relics, hours) = (number(0, 4.0) as u32, number(1, 1.5));
    let (islands, look) = (number(2, 6.0) as usize, number(3, 0.0) as u64);
    let deep = args.get(4).is_some_and(|order| order == "deep");
    let tries = number(5, 30.0) as u64;
    let shortest = (hours * HOUR as f64) as u64;
    let look = (look * MINUTE).max(1);
    // About how often somebody has set sail by then.
    let sailed = match relics {
        0..8 => 1,
        8..20 => 2,
        20..40 => 4,
        40..80 => 6,
        80..150 => 9,
        _ => 12,
    };
    let (have, _) = baskets::basket(&data, deep, relics);
    let only: Vec<&str> = args
        .get(6)
        .map_or(Vec::new(), |ids| ids.split(',').collect());
    let cases = cases(&data, &have, &only);
    let all: Vec<GameData> = (0..islands)
        .map(|island| {
            let mut data = data.clone();
            let map = data.maps.get_mut("first").unwrap();
            map.later_seeds.rotate_left(island);
            data
        })
        .collect();
    let idea =
        |data: &GameData, start: &Game| quick_plan(data, start, 0.02, Taste::SHARP, 2 * shortest);
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let threads = threads.saturating_sub(4).max(1);
    let work = |count: usize, one: &(dyn Fn(usize) + Sync)| {
        let next = AtomicUsize::new(0);
        std::thread::scope(|scope| {
            for _ in 0..threads {
                scope.spawn(|| {
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        if i >= count {
                            break;
                        }
                        one(i);
                    }
                });
            }
        });
    };
    // How many relics that run gives, and a good plan for it that all begin with.
    // Otherwise most of the difference is luck.
    let shared: Mutex<Vec<(u32, Vec<Action>)>> = Mutex::new(vec![(0, Vec::new()); islands]);
    work(islands, &|island| {
        let data = &all[island];
        let game = start(data, "first", &have, sailed);
        let rules = Rules {
            look,
            shortest,
            longest: shortest + 2 * look.max(MINUTE),
            goal: 0,
        };
        let found = discover(data, &game, &[idea(data, &game)], rules, tries * 2, 1);
        let plan: Vec<_> = found.bought.into_iter().map(|(_, a)| a).collect();
        // Fewer than a run needs can't be compared.
        let sail = &data.economy.sail;
        let goal = found
            .relics
            .max((sail.first + sail.more * sailed).min(sail.most));
        let rules = Rules {
            look,
            goal,
            ..Rules::ALWAYS
        };
        let again = discover(data, &game, &[plan], rules, tries * 2, 1);
        let plan = again.bought.into_iter().map(|(_, a)| a).collect();
        shared.lock().unwrap()[island] = (goal, plan);
    });
    let shared = shared.into_inner().unwrap();
    let done: Mutex<Vec<Vec<f64>>> = Mutex::new(vec![vec![0.0; islands]; cases.len()]);
    work(cases.len() * islands, &|i| {
        let (case, island) = (i / islands, i % islands);
        let data = &all[island];
        let game = start(data, "first", &cases[case].levels, sailed);
        let (goal, plan) = &shared[island];
        let rules = Rules {
            look,
            goal: *goal,
            ..Rules::ALWAYS
        };
        let mut ideas = vec![plan.clone(), idea(data, &game)];
        ideas.extend([1, 2, 3].map(|part| {
            let (first, rest) = plan.split_at(plan.len() * part / 4);
            with_ruins(data, &game, first, rest, 2 * shortest)
        }));
        let found = discover(data, &game, &ideas, rules, tries, 2);
        // Without a church there may be no way to so many.
        let there = found.sails && found.relics >= *goal;
        let hours = found.game.tick() as f64 / HOUR as f64;
        done.lock().unwrap()[case][island] = if there { hours } else { f64::NAN };
    });
    let done = done.into_inner().unwrap();
    // Without the islands where a run never got there.
    let mean = |values: &dyn Fn(usize) -> f64| {
        let known: Vec<f64> = (0..islands).map(values).filter(|v| !v.is_nan()).collect();
        known.iter().sum::<f64>() / known.len() as f64
    };
    let base = &done[0];
    let lost = done.iter().flatten().filter(|hours| hours.is_nan()).count();
    if lost > 0 {
        println!(
            "{lost} of {} runs never got there, and don't count.\n",
            cases.len() * islands
        );
    }
    println!(
        "After {relics} relics: {:.1} more take {:.2} h, looking every {} minutes.\n",
        mean(&|i| f64::from(shared[i].0)),
        mean(&|i| base[i]),
        look / MINUTE
    );
    println!(
        "| Upgrade | Price | Time saved | give or take | For each relic |\n|---|---|---|---|---|"
    );
    let mut rows: Vec<_> = (cases.iter().zip(&done).skip(1))
        .map(|(case, took)| {
            let saved = |i: usize| (1.0 - took[i] / base[i]) * 100.0;
            let all = mean(&saved);
            let off = mean(&|i| (saved(i) - all).powi(2));
            let off = (off / (islands.max(2) - 1) as f64).sqrt();
            (case, all, off, all / f64::from(case.cost.max(1)))
        })
        .collect();
    rows.sort_by(|a, b| b.1.total_cmp(&a.1));
    for (case, saved, off, each) in rows {
        println!(
            "| {} | {} | {saved:.0}% | {off:.0} | {each:.1}% |",
            case.name, case.cost
        );
    }
}
