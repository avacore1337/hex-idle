//! Tunes the simple bot (`tune <seconds>`), or compares it with the tuned one on
//! starts that it wasn't tuned on (`compare <starts>`).
mod shared;
use hex_core::{Game, GameData};
use hex_sim::bots::*;
use std::path::Path;
use std::sync::Mutex;
use std::time::{Duration, Instant};

fn best(data: &GameData, start: &Game, storage: f64, taste: Taste, hours: u64) -> (f64, u32, f64) {
    let plan = Plan {
        style: Style::Planner { storage },
        buys_levels: false,
        presence: Presence::Always,
        sailing: Sailing::Every(u64::MAX),
        ticks: hours * HOUR,
    };
    let log = play_with(data, start.clone(), plan, taste);
    let all = log.samples.iter().filter(|s| s.can_sail).map(|s| {
        (
            f64::from(s.relics) * HOUR as f64 / s.tick as f64,
            s.relics,
            s.tick as f64 / HOUR as f64,
        )
    });
    all.max_by(|a, b| a.0.total_cmp(&b.0)).unwrap_or_default()
}

fn main() {
    let data = hex_sim::load_data(Path::new("data")).unwrap();
    let args: Vec<String> = std::env::args().collect();
    let cases = shared::cases();
    if args[1] == "tune" {
        let secs: u64 = args[2].parse().unwrap();
        let starts: Vec<Game> = cases
            .iter()
            .map(|(_, u, s)| hex_sim::search::start(&data, "first", u, *s))
            .collect();
        let score = |storage: f64, taste: Taste| -> f64 {
            starts
                .iter()
                .map(|s| best(&data, s, storage, taste, 6).0.max(0.1).ln())
                .sum::<f64>()
                / starts.len() as f64
        };
        let base = score(0.5, Taste::default());
        println!("default {:.2}/h", base.exp());
        let top = Mutex::new((base, 0.5, Taste::default()));
        let begin = Instant::now();
        std::thread::scope(|scope| {
            for t in 0..15u64 {
                let (top, score) = (&top, &score);
                scope.spawn(move || {
                    let mut x = t * 7919 + 1;
                    let mut n = move || {
                        x ^= x << 13;
                        x ^= x >> 7;
                        x ^= x << 17;
                        (x % 1_000_000) as f64 / 1e6
                    };
                    for _ in 0..5 {
                        n();
                    }
                    while begin.elapsed() < Duration::from_secs(secs) {
                        let (_, s, k): (f64, f64, Taste) = *top.lock().unwrap();
                        let wide = if n() < 0.3 { 1.5 } else { 0.4 };
                        let mut m = |v: f64| {
                            if n() < 0.5 {
                                v
                            } else {
                                v * ((n() - 0.5) * 2.0 * wide).exp()
                            }
                        };
                        let storage = m(s.max(0.05));
                        let taste = Taste {
                            reach: m(k.reach).min(2.4),
                            patience: m(k.patience),
                            least_patience: m(k.least_patience),
                            foresight: m(k.foresight),
                            grows_to: (m(f64::from(k.grows_to)).round() as u16).clamp(1, 12),
                            room_for_prizes: m(k.room_for_prizes),
                            gives_orders: true,
                        };
                        let value = score(storage, taste);
                        let mut top = top.lock().unwrap();
                        if value > top.0 {
                            *top = (value, storage, taste);
                            println!(
                                "{:?} {:.2}/h {storage:.2} {taste:?}",
                                begin.elapsed(),
                                value.exp()
                            );
                        }
                    }
                });
            }
        });
        return;
    }
    let count: u64 = args[2].parse().unwrap();
    let ids: Vec<&String> = data.upgrades.keys().collect();
    let one = |seed: u64| -> (usize, f64, f64) {
        // Random purchases, in an order that is allowed.
        let mut x = seed * 7919 + 1;
        let mut below = |n: usize| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            (x >> 11) as usize % n
        };
        let mut levels: Vec<(&str, u16)> = vec![("blessing", 1)];
        let wanted = 3 + below(40);
        for _ in 0..4000 {
            if levels.iter().map(|(_, l)| usize::from(*l)).sum::<usize>() >= wanted {
                break;
            }
            let id = ids[below(ids.len())].as_str();
            let info = &data.upgrades[id];
            let owned = |id: &str| levels.iter().position(|(other, _)| *other == id);
            let level = owned(id).map_or(0, |at| levels[at].1);
            let open = info.requires.iter().all(|id| owned(id).is_some());
            if !open || info.spend_first > 0 || info.gold_cost(level).micros() > 0 {
                continue;
            }
            if info.costs.get(usize::from(level)).is_some_and(|c| *c <= 6) {
                match owned(id) {
                    Some(at) => levels[at].1 += 1,
                    None => levels.push((id, 1)),
                }
            }
        }
        let start = hex_sim::search::start(&data, "first", &levels, 3);
        let simple = best(&data, &start, 0.5, Taste::default(), 6);
        let sharp = best(&data, &start, 0.02, Taste::SHARP, 6);
        (levels.len(), simple.0, sharp.0)
    };
    let all: Vec<_> = std::thread::scope(|scope| {
        let threads: Vec<_> = (0..12)
            .map(|t| {
                let one = &one;
                scope.spawn(move || (t..count).step_by(12).map(one).collect::<Vec<_>>())
            })
            .collect();
        threads
            .into_iter()
            .flat_map(|t| t.join().unwrap())
            .collect()
    });
    let mut better: Vec<f64> = Vec::new();
    for (upgrades, simple, sharp) in &all {
        println!("{upgrades} upgrades: simple {simple:.2}/h, tuned {sharp:.2}/h");
        better.push(sharp / simple.max(0.01));
    }
    better.sort_by(f64::total_cmp);
    println!(
        "tuned is {:.2} times as fast in the middle, worse in {} of {count}, never sails in {}",
        better[better.len() / 2],
        better.iter().filter(|b| **b < 1.0).count(),
        better.iter().filter(|b| **b == 0.0).count(),
    );
}
