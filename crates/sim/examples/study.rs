//! Two questions about a start (0 to 4). What each upgrade is worth:
//! `study value <start> <seconds> <least hours>`. And what longer runs give:
//! `study length <start> <seconds> <minutes between looks, 0 for always>`.
mod shared;
use hex_core::{Action, Game, GameData};
use hex_sim::bots::{HOUR, MINUTE, Taste};
use hex_sim::search::*;
use std::path::Path;
use std::time::Duration;

fn seeds(data: &GameData, game: &Game, rules: Rules, more: &[Vec<Action>]) -> Vec<Vec<Action>> {
    let hours = (rules.shortest / HOUR + 5) * HOUR;
    let mut all: Vec<_> = [
        (0.5, Taste::default()),
        (0.02, Taste::SHARP),
        (0.1, Taste::SHARP),
    ]
    .iter()
    .map(|(s, t)| simple_plan(data, game, *s, *t, hours))
    .collect();
    all.extend(more.iter().cloned());
    all
}

/// The same start with one upgrade more, if it can be bought with relics alone.
fn with(data: &GameData, case: &shared::Case, id: &'static str) -> Option<(Game, u32, u16)> {
    let (_, upgrades, sailed) = case;
    let info = &data.upgrades[id];
    let level = |id: &str| {
        upgrades
            .iter()
            .find(|(other, _)| *other == id)
            .map_or(0, |(_, level)| *level)
    };
    let now = level(id);
    let cost = *info.costs.get(usize::from(now))?;
    if info.spend_first > 0
        || info.gold_cost(now).micros() > 0
        || info.requires.iter().any(|id| level(id) == 0)
    {
        return None;
    }
    let mut more = upgrades.clone();
    more.retain(|(other, _)| *other != id);
    more.push((id, now + 1));
    Some((start(data, "first", &more, *sailed), cost, now + 1))
}

fn main() {
    let data = hex_sim::load_data(Path::new("data")).unwrap();
    let args: Vec<String> = std::env::args().collect();
    let cases = shared::cases();
    let (name, upgrades, sailed) = &cases[args[2].parse::<usize>().unwrap()];
    let seconds: f64 = args[3].parse().unwrap();
    let start = start(&data, "first", upgrades, *sailed);
    if args[1] == "length" {
        let looks: u64 = args[4].parse().unwrap();
        for hours in [0u64, 1, 2, 4, 8, 16] {
            let rules = Rules {
                look: (looks * MINUTE).max(1),
                longest: 48 * HOUR,
                shortest: hours * HOUR,
                goal: 0,
            };
            let from = seeds(&data, &start, rules, &[]);
            let found = search(
                &data,
                &start,
                &from,
                rules,
                Effort {
                    time: Duration::from_secs_f64(seconds),
                    threads: 15,
                    heat: 0.01,
                    seed: 1,
                },
            );
            prove(&data, &start, &found, rules).unwrap();
            let p = picture(&data, &start, &found, rules);
            println!(
                "{name}, looks every {looks} min, at least {hours} h: {} relics after {:.2} h, {:.2}/h, castle {}, boosters {:.2} +{:.0}%, {} purchases, {:?}",
                found.score.relics,
                found.score.ticks as f64 / HOUR as f64,
                found.score.rate,
                p.core,
                p.boosters.near,
                p.boosters.percent,
                p.times.len(),
                p.buildings
            );
        }
        return;
    }
    // Buying at any moment, or small differences are rounded away.
    let least: u64 = args[4].parse().unwrap();
    let rules = Rules {
        look: 1,
        longest: 48 * HOUR,
        shortest: least * HOUR,
        goal: 0,
    };
    // The base is searched just as hard as each of the others gets, on top.
    let from = seeds(&data, &start, rules, &[]);
    let base = search(
        &data,
        &start,
        &from,
        rules,
        Effort {
            time: Duration::from_secs_f64(seconds * 8.0),
            threads: 15,
            heat: 0.01,
            seed: 1,
        },
    );
    // One thread for each, and the base takes part as if it were an upgrade.
    let mut all: Vec<(String, Game, u32, u16)> = (0..5)
        .map(|_| ("nothing".into(), start.clone(), 0, 0))
        .collect();
    all.extend(data.upgrades.keys().filter_map(|id| {
        let id: &'static str = Box::leak(id.clone().into_boxed_str());
        let (game, cost, level) = with(&data, &cases[args[2].parse::<usize>().unwrap()], id)?;
        Some((id.to_owned(), game, cost, level))
    }));
    let next = std::sync::atomic::AtomicUsize::new(0);
    let done = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..15 {
            scope.spawn(|| {
                loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some((id, game, cost, level)) = all.get(i) else {
                        break;
                    };
                    let from = seeds(&data, game, rules, std::slice::from_ref(&base.plan));
                    let found = search(
                        &data,
                        game,
                        &from,
                        rules,
                        Effort {
                            time: Duration::from_secs_f64(seconds * 4.0),
                            threads: 1,
                            heat: 0.005,
                            seed: 7 + i as u64,
                        },
                    );
                    done.lock()
                        .unwrap()
                        .push((id.clone(), *level, *cost, found.score));
                }
            });
        }
    });
    let mut done = done.into_inner().unwrap();
    done.sort_by(|a, b| b.3.rate.total_cmp(&a.3.rate));
    println!(
        "{name}, at least {least} h: base {:.2}/h, {} relics after {:.2} h",
        base.score.rate,
        base.score.relics,
        base.score.ticks as f64 / HOUR as f64
    );
    let copies: Vec<f64> = done
        .iter()
        .filter(|d| d.0 == "nothing")
        .map(|d| d.3.rate)
        .collect();
    let zero = copies[copies.len() / 2];
    for (id, level, cost, score) in done {
        println!(
            "| {id} {level} | {cost} | {:+.1}% | {} after {:.2} h |",
            (score.rate / zero - 1.0) * 100.0,
            score.relics,
            score.ticks as f64 / HOUR as f64
        );
    }
}
