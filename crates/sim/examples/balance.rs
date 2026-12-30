//! The targets of DESIGN.md section 6 that need scouts and many islands:
//! `balance [goals|runs|short|careers|habits|worth]`, or everything. Bots play each case on
//! the 20 islands, and the numbers are the middle ones. `worth <upgrade>`
//! measures only that one.
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use hex_core::{Effect, GameData};
use hex_sim::bots::{
    HOUR, Habits, Log, MINUTE, Plan, Presence, Sailing, Style, Taste, play, play_from, play_with,
};
use hex_sim::search::start;

type Levels = Vec<(&'static str, u16)>;

/// What a player may have in run 4, after about 13 relics.
const RUN_4: [(&str, u16); 8] = [
    ("blessing", 1),
    ("lumber_mill", 1),
    ("masons_yard", 1),
    ("smelter", 1),
    ("supplies", 1),
    ("longer_sight", 1),
    ("more_timber", 1),
    ("more_stone", 1),
];
/// And after about 90.
const RUN_9: [(&str, u16); 18] = [
    ("blessing", 1),
    ("lumber_mill", 1),
    ("masons_yard", 1),
    ("smelter", 1),
    ("windmill", 1),
    ("supplies", 3),
    ("longer_sight", 1),
    ("free_claims", 2),
    ("more_timber", 4),
    ("more_stone", 4),
    ("more_metal", 4),
    ("more_food", 3),
    ("more_storage", 3),
    ("better_mills", 1),
    ("better_yards", 1),
    ("better_smelters", 1),
    ("cheaper_churches", 2),
    ("bridge", 1),
];
const FIRST_SCOUTS: [&str; 5] = [
    "scouts",
    "good_boots",
    "sharp_spades",
    "spyglass",
    "swimming",
];

/// All levels of these upgrades.
fn full(data: &GameData, ids: impl IntoIterator<Item = &'static str>) -> Levels {
    ids.into_iter()
        .map(|id| (id, data.upgrades[id].costs.len() as u16))
        .collect()
}

fn scouting(data: &GameData) -> Vec<&'static str> {
    let is_one = |id: &&String| matches!(data.upgrades[*id].effect, Effect::Scouts(_));
    let ids = data.upgrades.keys().filter(is_one);
    ids.map(|id| &*id.clone().leak()).collect()
}

/// Runs all of them on every core, and returns the results in the same order.
fn all<T: Send, J: Sync>(jobs: &[J], work: impl Fn(&J) -> T + Sync) -> Vec<T> {
    let next = AtomicUsize::new(0);
    let done = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        // Fewer when started with `taskset`, to leave cores for others.
        let cores = std::thread::available_parallelism().map_or(1, usize::from);
        for _ in 0..cores.min(14) {
            scope.spawn(|| {
                while let Some((index, job)) = {
                    let index = next.fetch_add(1, Ordering::Relaxed);
                    jobs.get(index).map(|job| (index, job))
                } {
                    let result = work(job);
                    done.lock().unwrap().push((index, result));
                }
            });
        }
    });
    let mut done = done.into_inner().unwrap();
    done.sort_by_key(|(index, _)| *index);
    done.into_iter().map(|(_, result)| result).collect()
}

fn middle(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    values.get(values.len() / 2).copied().unwrap_or(f64::NAN)
}

/// One run on each island, without sailing.
fn runs(data: &GameData, levels: &Levels, sailed: u32, hours: u64, gives_orders: bool) -> Vec<Log> {
    let islands: Vec<u32> = (0..data.maps["first"].later_seeds.len() as u32).collect();
    all(&islands, |island| {
        // The same islands whatever the case.
        let game = start(data, "first", levels, sailed + island);
        let plan = Plan {
            style: Style::Planner { storage: 0.3 },
            buys_levels: false,
            presence: Presence::Always,
            sailing: Sailing::Never,
            ticks: hours * HOUR,
        };
        let taste = Taste {
            gives_orders,
            ..Taste::default()
        };
        play_with(data, game, plan, taste)
    })
}

fn at(log: &Log, tick: u64) -> &hex_sim::bots::Sample {
    let before = log.samples.iter().take_while(|s| s.tick <= tick);
    before.last().expect("there is one at the start")
}

fn time_to(log: &Log, relics: u32) -> f64 {
    log.time_to(relics)
        .map_or(f64::INFINITY, |t| t as f64 / MINUTE as f64)
}

fn show_runs(data: &GameData) {
    println!("\nRun 4 | min to 6 | 1h | 2h | 4h | 8h | 12h | of which scouts: 2h | 4h | 8h");
    let with = |more: Levels| -> Levels { RUN_4.iter().copied().chain(more).collect() };
    let first = full(data, FIRST_SCOUTS);
    let cases = [
        ("no scouts", with(vec![]), true),
        ("a scout, no orders", with(vec![("scouts", 1)]), false),
        ("a scout, orders", with(vec![("scouts", 1)]), true),
        ("first cluster, no orders", with(first.clone()), false),
        ("first cluster, orders", with(first), true),
    ];
    for (name, levels, orders) in cases {
        let logs = runs(data, &levels, 3, 12, orders);
        let relics = |hours: u64| {
            middle(
                logs.iter()
                    .map(|l| at(l, hours * HOUR).relics.into())
                    .collect(),
            )
        };
        let scouts = |hours: u64| {
            middle(
                logs.iter()
                    .map(|l| at(l, hours * HOUR).from_scouts.into())
                    .collect(),
            )
        };
        println!(
            "{name} | {:.0} | {} | {} | {} | {} | {} | {} | {} | {}",
            middle(logs.iter().map(|l| time_to(l, 6)).collect()),
            relics(1),
            relics(2),
            relics(4),
            relics(8),
            relics(12),
            scouts(2),
            scouts(4),
            scouts(8)
        );
    }
}

/// Relics per hour if every run is this long.
fn show_short(data: &GameData) {
    const MINUTES: [u64; 10] = [20, 30, 45, 60, 90, 120, 180, 240, 480, 720];
    println!("\nRelics per hour by length of a run, the least to sail is 9 | {MINUTES:?}");
    let every = full(data, scouting(data));
    let run_9: Levels = RUN_9.to_vec();
    let cases = [
        ("run 9, no scouts", run_9.clone()),
        (
            "run 9, first cluster",
            [run_9.clone(), full(data, FIRST_SCOUTS)].concat(),
        ),
        ("run 9, every scout upgrade", [run_9, every].concat()),
    ];
    for (name, levels) in cases {
        let logs = runs(data, &levels, 9, 12, true);
        let rate = |minutes: u64| {
            let rates = logs.iter().map(|log| {
                let sample = at(log, minutes * MINUTE);
                // These bots never sail, so they don't build the harbour.
                if sample.relics >= 9 && sample.harbour_allowed {
                    f64::from(sample.relics) * 60.0 / minutes as f64
                } else {
                    0.0
                }
            });
            middle(rates.collect())
        };
        let earliest = logs.iter().map(|log| {
            let mut samples = log.samples.iter();
            let first = samples.find(|s| s.relics >= 9 && s.harbour_allowed);
            first.map_or(f64::INFINITY, |s| s.tick as f64 / MINUTE as f64)
        });
        let rates: Vec<String> = MINUTES.map(|m| format!("{:.1}", rate(m))).to_vec();
        println!(
            "{name} | first after {:.0} min | {}",
            middle(earliest.collect()),
            rates.join(" | ")
        );
    }
}

fn show_careers(data: &GameData) {
    println!(
        "\nUntil winning | storage | bridge in run (after h) | scouts | pass | chart | the runs"
    );
    let mut jobs = Vec::new();
    for (who, presence) in [
        ("always", Presence::Always),
        ("semi-idle", Presence::Sometimes(Habits::SEMI_IDLE)),
        ("looks in", Presence::Sometimes(Habits::LOOKS_IN)),
    ] {
        for storage in [0.2, 0.35, 0.5, 0.7, 1.0] {
            jobs.push((who, presence, storage));
        }
    }
    let logs = all(&jobs, |(_, presence, storage)| {
        let plan = Plan {
            style: Style::Planner { storage: *storage },
            buys_levels: false,
            presence: *presence,
            sailing: Sailing::Towards("sea_chart"),
            ticks: 400 * HOUR,
        };
        let game = start(data, "first", &Vec::new(), 0);
        play_from(data, game, plan)
    });
    for ((who, _, storage), log) in jobs.iter().zip(&logs) {
        let bought = |id: &str| {
            let event = log
                .events
                .iter()
                .find(|e| e.what == id && e.action == "buy_upgrade");
            event.map_or("never".to_owned(), |event| {
                let runs = log.sailed.iter().take(event.run as usize);
                let ticks: u64 = runs.map(|r| r.ticks).sum();
                format!("{} ({:.0})", event.run, ticks as f64 / HOUR as f64)
            })
        };
        let runs = log
            .sailed
            .iter()
            .map(|r| format!("{:.1}h:{}", r.ticks as f64 / HOUR as f64, r.relics));
        println!(
            "{who} | {storage} | {} | {} | {} | {} | {}",
            bought("bridge"),
            bought("scouts"),
            bought("mountain_pass"),
            bought("sea_chart"),
            runs.collect::<Vec<_>>().join(" ")
        );
    }
}

/// How much it matters when and how often a player is there. Each of them plays
/// until winning, with other islands in another order each time. `habits <text>
/// <times>` measures only the cases with that in their name, and so many times.
fn show_habits(data: &GameData) {
    let only = std::env::args().nth(2).unwrap_or_default();
    let times = std::env::args().nth(3).and_then(|n| n.parse().ok());
    let times: usize = times.unwrap_or(3);
    println!(
        "\nUntil winning, the middle of {times} | hours (least to most) | × always there | runs | hours per run | relics per run | present | sessions per day | minutes per session | longest break (h) | without a purchase"
    );
    let (idle, looks) = (Habits::SEMI_IDLE, Habits::LOOKS_IN);
    let sometimes = Presence::Sometimes;
    let mut cases = vec![
        ("always there".to_owned(), Presence::Always),
        ("semi-idle".to_owned(), sometimes(idle)),
        ("looks in".to_owned(), sometimes(looks)),
    ];
    let mut add = |name: String, change: &dyn Fn(&mut Habits)| {
        for (who, mut habits) in [("semi-idle", idle), ("looks in", looks)] {
            change(&mut habits);
            // The others already are like this.
            if habits != idle && habits != looks {
                cases.push((format!("{who}, {name}"), sometimes(habits)));
            }
        }
    };
    for minutes in [1, 2, 5, 10] {
        let name = format!("leaves after {minutes} min");
        add(name, &|habits| habits.patience = minutes * MINUTE);
    }
    for minutes in [20, 60, 120] {
        let name = format!("stays up to {minutes} min");
        add(name, &|habits| habits.longest_session = minutes * MINUTE);
    }
    for minutes in [30, 60, 120, 180] {
        let name = format!("breaks of at least {minutes} min");
        add(name, &|habits| {
            habits.shortest_break = minutes * MINUTE;
            habits.longest_break = habits.longest_break.max(habits.shortest_break);
        });
    }
    for hours in [2, 4, 16] {
        let name = format!("breaks up to {hours} h");
        add(name, &|habits| habits.longest_break = hours * HOUR);
    }
    for hour in [8, 13, 22] {
        let name = format!("begins at {hour}:00");
        add(name, &|habits| habits.begins_at = hour * HOUR);
    }
    // The others are compared with whoever is always there.
    cases.retain(|(name, presence)| {
        *presence == Presence::Always || format!("{name},").contains(&only)
    });
    let worlds: Vec<GameData> = (0..times)
        .map(|time| {
            let mut data = data.clone();
            let map = data.maps.get_mut("first").unwrap();
            if time > 0 {
                let by = time * map.later_seeds.len() / times;
                map.later_seeds.rotate_left(by);
                std::mem::swap(&mut map.seed, &mut map.later_seeds[0]);
            }
            data
        })
        .collect();
    let jobs: Vec<(Presence, &GameData)> = (cases.iter())
        .flat_map(|(_, presence)| worlds.iter().map(|world| (*presence, world)))
        .collect();
    let logs = all(&jobs, |(presence, data)| {
        let plan = Plan {
            style: Style::Planner { storage: 0.5 },
            buys_levels: false,
            presence: *presence,
            sailing: Sailing::Towards("sea_chart"),
            ticks: 400 * HOUR,
        };
        play(data, "first", plan)
    });
    let hours = |ticks: u64| ticks as f64 / HOUR as f64;
    let won = |log: &Log| log.finished.map_or(f64::INFINITY, hours);
    let logs: Vec<&[Log]> = logs.chunks(times).collect();
    for ((name, _), these) in cases.iter().zip(&logs) {
        let of = |value: &dyn Fn(&Log) -> f64| middle(these.iter().map(value).collect());
        let runs = |log: &Log| log.sailed.len().max(1) as f64;
        // Against somebody who is always there on the same islands.
        let times = these.iter().zip(logs[0]);
        let times = middle(times.map(|(log, always)| won(log) / won(always)).collect());
        println!(
            "{name} | {:.0} ({:.0} to {:.0}) | {times:.1} | {} | {:.1} | {:.0} | {:.0}% | {:.1} | {:.0} | {:.1} | {:.0}%",
            of(&won),
            these.iter().map(won).fold(f64::INFINITY, f64::min),
            these.iter().map(won).fold(0.0, f64::max),
            of(&runs),
            of(&|log| won(log) / runs(log)),
            of(&|log| f64::from(log.collected()) / runs(log)),
            100.0 * of(&Log::share_present),
            of(&|log| log.sessions_per_day().unwrap_or(f64::NAN)),
            of(&|log| {
                let day = 24.0 * 60.0 * log.share_present();
                day / log.sessions_per_day().unwrap_or(f64::NAN)
            }),
            of(&|log| hours(log.breaks().into_iter().max().unwrap_or(0))),
            of(&|log| {
                let empty = log.sessions.iter().filter(|s| s.purchases == 0);
                100.0 * empty.count() as f64 / log.sessions.len().max(1) as f64
            }),
        );
    }
}

/// What a run is worth with everything for scouts that comes before an upgrade,
/// and with it.
fn show_worth(data: &GameData) {
    println!(
        "\nUpgrade | cost | relics after 1h, 2h, 4h without | and with it | from scouts after 4h"
    );
    let base: BTreeMap<&str, u16> = RUN_9.into_iter().collect();
    let needs = |id: &str| -> Vec<&'static str> {
        let mut all = Vec::new();
        let mut open = vec![id.to_owned()];
        while let Some(id) = open.pop() {
            for required in &data.upgrades[&id].requires {
                if !base.contains_key(required.as_str()) {
                    all.push(&*required.clone().leak());
                    open.push(required.clone());
                }
            }
        }
        all
    };
    let mut ids = scouting(data);
    ids.sort_by_key(|id| data.upgrades[*id].costs[0]);
    let only = std::env::args().nth(2);
    for id in ids.iter().copied() {
        if only.as_deref().is_some_and(|only| only != id) {
            continue;
        }
        let price = data.upgrades[id].costs[0];
        let mut before = base.clone();
        for id in needs(id) {
            before.insert(id, 1);
        }
        // Someone who buys this one has all levels that cost less, but nothing
        // that grows from it.
        let others = ids.iter().copied();
        for other in others.filter(|other| *other != id && price > 5 && !needs(other).contains(&id))
        {
            let costs = &data.upgrades[other].costs;
            let levels = costs.iter().filter(|cost| **cost < price).count();
            if levels > 0 {
                before.insert(other, levels as u16);
            }
        }
        before.remove(id);
        // Swimming is for whoever can't cross the river yet.
        if id == "swimming" {
            before.remove("bridge");
        }
        let mut after = before.clone();
        after.insert(id, data.upgrades[id].costs.len() as u16);
        let measure = |levels: BTreeMap<&'static str, u16>| {
            let logs = runs(data, &levels.into_iter().collect(), 9, 4, true);
            let mean = |of: &dyn Fn(&Log) -> u32| {
                logs.iter().map(|l| f64::from(of(l))).sum::<f64>() / logs.len() as f64
            };
            let relics = [1, 2, 4].map(|h| mean(&|l| at(l, h * HOUR).relics));
            (relics, mean(&|l| at(l, 4 * HOUR).from_scouts))
        };
        let (without, scouts) = measure(before.into_iter().collect());
        let (with, more) = measure(after.into_iter().collect());
        let show = |r: [f64; 3]| r.map(|r| format!("{r:.1}")).join(" ");
        println!(
            "{id} | {:?} | {} | {} | {scouts:.1} → {more:.1}",
            data.upgrades[id].costs,
            show(without),
            show(with)
        );
    }
}

/// What the bridge and the pass add to a run, and where the land of a run is.
fn show_goals(data: &GameData) {
    println!(
        "\nWith | relics after 2h, 4h, 8h, 12h | islands where a wall was crossed | most land in the"
    );
    let mut base = [RUN_9.to_vec(), full(data, FIRST_SCOUTS)].concat();
    base.retain(|(id, _)| *id != "bridge");
    for (name, goals) in [
        ("neither", &[][..]),
        ("the bridge", &["bridge"]),
        ("both", &["bridge", "mountain_pass"]),
    ] {
        let levels = base.iter().copied().chain(goals.iter().map(|id| (*id, 1)));
        let logs = runs(data, &levels.collect(), 9, 12, true);
        let relics = [2, 4, 8, 12].map(|hours| {
            let all = logs.iter().map(|l| f64::from(at(l, hours * HOUR).relics));
            format!("{:.1}", all.sum::<f64>() / logs.len() as f64)
        });
        let crossed = logs.iter().filter(|log| {
            let mut built = log.events.iter().filter(|e| e.action == "build");
            built.any(|e| goals.contains(&e.what.as_str()))
        });
        let mut sides: BTreeMap<&str, u32> = BTreeMap::new();
        for log in &logs {
            let mut tiles: BTreeMap<&str, u32> = BTreeMap::new();
            for tile in log.first_claims(1, 20) {
                let (q, r) = tile.split_once(',').unwrap();
                let (q, r): (i32, i32) = (q.parse().unwrap(), r.parse().unwrap());
                let side = match (2 * q + r, r) {
                    (_, r) if r <= -2 => "north",
                    (_, r) if r >= 2 => "south",
                    (x, _) if x > 0 => "east",
                    _ => "west",
                };
                *tiles.entry(side).or_default() += 1;
            }
            if let Some((side, _)) = tiles.into_iter().max_by_key(|(_, count)| *count) {
                *sides.entry(side).or_default() += 1;
            }
        }
        println!(
            "{name} | {} | {} | {sides:?}",
            relics.join(" "),
            crossed.count()
        );

        let spec = &data.maps["first"];
        let mut claimed: BTreeMap<(String, u32), u32> = BTreeMap::new();
        for (island, log) in (0..).zip(&logs) {
            let map = hex_core::generate(spec, spec.seed_after(9 + island));
            for event in log.events.iter().filter(|e| e.action == "claim_ruins") {
                let tile = map.keys().find(|t| t.to_string() == event.tile).unwrap();
                let key = (map[tile].clone(), tile.distance(hex_core::Hex::CENTRE));
                *claimed.entry(key).or_default() += 1;
            }
        }
        let claimed: Vec<String> = claimed
            .into_iter()
            .map(|((kind, distance), count)| format!("{kind} {distance}: {count}"))
            .collect();
        println!("  ruins claimed: {}", claimed.join(", "));
    }
}

fn main() {
    let data = hex_sim::load_data(Path::new("data")).unwrap();
    let what = std::env::args().nth(1).unwrap_or_default();
    type Show = fn(&GameData);
    let parts: [(&str, Show); 6] = [
        ("habits", show_habits),
        ("goals", show_goals),
        ("runs", show_runs),
        ("short", show_short),
        ("careers", show_careers),
        ("worth", show_worth),
    ];
    for (name, show) in parts {
        if what.is_empty() || what == name {
            show(&data);
        }
    }
}
