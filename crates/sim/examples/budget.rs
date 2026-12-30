//! What a time budget brings: how many relics a run gives after how long, with
//! more and more upgrades, and which lengths of runs in a row bring the most.
//!
//! `budget [tries] [look] [quick|deep] [towns]`: how many plans to try before
//! each step, the minutes between two looks at the game (0 for always there),
//! what to buy first at the shrine, and whether to show what the towns look like.
//! The player plans well, but only knows the land they have seen. Uses `data` in
//! the current folder.
mod baskets;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use hex_core::{Action, Game, GameData};
use hex_sim::bots::{Boosters, HOUR, MINUTE, Taste, quick_plan};
use hex_sim::search::{Discovered, Rules, discover, start};

/// Relics spent before the run, and how many runs ended before it.
const SPENT: [(u32, u32); 7] = [
    (0, 0),
    (4, 1),
    (10, 2),
    (22, 4),
    (45, 6),
    (90, 9),
    (180, 12),
];
const HOURS: [f64; 6] = [1.0, 1.5, 2.5, 4.0, 6.0, 12.0];
const BUDGETS: [f64; 5] = [6.0, 12.0, 24.0, 48.0, 96.0];

/// Between the measured ones.
fn between(table: &[Vec<f64>], spent: f64, hours: usize) -> f64 {
    let last = SPENT.len() - 1;
    for i in 0..last {
        let (low, high) = (f64::from(SPENT[i].0), f64::from(SPENT[i + 1].0));
        if spent <= high {
            let part = (spent - low) / (high - low);
            return table[i][hours] * (1.0 - part) + table[i + 1][hours] * part;
        }
    }
    table[last][hours]
}

/// The most relics after each half hour, and the runs that bring them. Having more
/// is never worse, so only the best way to each moment counts.
fn best(table: &[Vec<f64>], halves: usize, first: Option<usize>) -> (f64, Vec<f64>) {
    let length = |h: usize| (HOURS[h] * 2.0) as usize;
    let mut most: Vec<Option<(f64, Vec<f64>)>> = vec![None; halves + 1];
    match first {
        Some(h) if length(h) <= halves => most[length(h)] = Some((table[0][h], vec![HOURS[h]])),
        _ => most[0] = Some((0.0, Vec::new())),
    }
    for now in 0..=halves {
        let Some((spent, runs)) = most[now].clone() else {
            continue;
        };
        for (h, &hours) in HOURS.iter().enumerate() {
            let brings = between(table, spent, h);
            let then = now + length(h);
            if then <= halves && brings > 0.0 {
                let better = most[then].as_ref().is_none_or(|m| m.0 < spent + brings);
                if better {
                    let mut runs = runs.clone();
                    runs.push(hours);
                    most[then] = Some((spent + brings, runs));
                }
            }
        }
    }
    let all = most.into_iter().flatten();
    all.max_by(|a, b| a.0.total_cmp(&b.0)).unwrap_or_default()
}

fn town(data: &GameData, game: &Game) -> String {
    let view = game.view();
    let boosters = Boosters::of(data, &view.tiles);
    let mut kinds = BTreeMap::<&str, Vec<u16>>::new();
    for placed in view.tiles.values().filter_map(|t| t.building.as_ref()) {
        kinds
            .entry(&placed.building)
            .or_default()
            .push(placed.level);
    }
    let each = kinds.into_iter().map(|(kind, mut levels)| {
        levels.sort_unstable_by(|a, b| b.cmp(a));
        format!("{kind} {levels:?}")
    });
    let relics = &view.relics;
    let known = relics.from_core + relics.from_ruins + relics.from_scouts;
    format!(
        "{} tiles, castle {}, {:.1} boosters +{:.0}%, relics {} castle {} ruins {} scouts {} churches: {}",
        view.tiles.values().filter(|t| t.owned).count(),
        view.core.level,
        boosters.near,
        boosters.percent,
        relics.from_core,
        relics.from_ruins,
        relics.from_scouts,
        game.worth() - known,
        each.collect::<Vec<_>>().join(", "),
    )
}

fn main() {
    let data = hex_sim::load_data(Path::new("data")).unwrap();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let tries: u64 = args.first().map_or(40, |a| a.parse().unwrap());
    let look: u64 = args.get(1).map_or(0, |a| a.parse().unwrap());
    let deep = args.get(2).is_some_and(|order| order == "deep");
    let starts: Vec<(Game, u32)> = SPENT
        .iter()
        .map(|(relics, sailed)| {
            let (bought, left) = baskets::basket(&data, deep, *relics);
            (start(&data, "first", &bought, *sailed), left)
        })
        .collect();
    let longest = (HOURS[HOURS.len() - 1] * HOUR as f64) as u64;
    let ideas: Vec<[Vec<Action>; 1]> = std::thread::scope(|scope| {
        let data = &data;
        let idea = |start| move || [quick_plan(data, start, 0.02, Taste::SHARP, longest)];
        let all: Vec<_> = starts.iter().map(|(g, _)| scope.spawn(idea(g))).collect();
        all.into_iter().map(|t| t.join().unwrap()).collect()
    });
    let cells = SPENT.len() * HOURS.len();
    let next = AtomicUsize::new(0);
    let done: Mutex<Vec<Option<Discovered>>> = Mutex::new((0..cells).map(|_| None).collect());
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    std::thread::scope(|scope| {
        for _ in 0..threads.saturating_sub(4).max(1) {
            scope.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    if i >= cells {
                        break;
                    }
                    // The long ones first, so that they don't finish last alone.
                    let i = cells - 1 - i;
                    let (row, column) = (i % SPENT.len(), i / SPENT.len());
                    let shortest = (HOURS[column] * HOUR as f64) as u64;
                    let rules = Rules {
                        look: (look * MINUTE).max(1),
                        shortest,
                        goal: 0,
                        longest: shortest + 2 * (look * MINUTE).max(MINUTE),
                    };
                    let found = discover(&data, &starts[row].0, &ideas[row], rules, tries, 1);
                    done.lock().unwrap()[row * HOURS.len() + column] = Some(found);
                }
            });
        }
    });
    let done: Vec<Discovered> = done.into_inner().unwrap().into_iter().flatten().collect();
    println!("Relics after this many hours. `!` can't set sail then.\n");
    print!("| Spent |");
    for hours in HOURS {
        print!(" {hours} h |");
    }
    println!("\n|---|{}", "---|".repeat(HOURS.len()));
    let mut table = Vec::new();
    for (row, (spent, _)) in SPENT.iter().enumerate() {
        print!("| {} |", spent - starts[row].1);
        let mut line = Vec::new();
        for found in &done[row * HOURS.len()..(row + 1) * HOURS.len()] {
            print!(" {}{} |", found.relics, if found.sails { "" } else { "!" });
            let counts = if found.sails { found.relics } else { 0 };
            line.push(f64::from(counts));
        }
        println!();
        table.push(line);
    }
    println!("\nThe best runs for a budget, and the best ones that start with 6 h:\n");
    for budget in BUDGETS {
        let halves = (budget * 2.0) as usize;
        let (relics, lengths) = best(&table, halves, None);
        let (long, then) = best(&table, halves, Some(4));
        println!("- {budget} h: {relics:.0} with {lengths:?}. Else {long:.0} with {then:?}");
    }
    if args.len() > 3 {
        println!("\nThe towns:\n");
        for (row, (spent, _)) in SPENT.iter().enumerate() {
            for column in [1, 4, 5] {
                let game = &done[row * HOURS.len() + column].game;
                println!(
                    "- {spent} relics, {} h: {}",
                    HOURS[column],
                    town(&data, game)
                );
            }
        }
    }
}
