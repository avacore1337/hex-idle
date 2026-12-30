//! Several runs in a row, searching for both the purchases at the shrine and the
//! plan of each run: `career <always|minute|checkin> <runs> <speed> <seed>`. At
//! speed 1, a run takes two to three minutes.
use hex_core::{Action, Game, GameData};
use hex_sim::bots::{HOUR, MINUTE, Taste};
use hex_sim::search::*;
use std::collections::BTreeMap;
use std::path::Path;
use std::time::Duration;

struct Dice(u64);
impl Dice {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as usize % n.max(1)
    }
}

/// Spends as much as possible on random things.
fn basket(ended: &Game, dice: &mut Dice) -> (Game, Vec<String>) {
    let mut game = ended.clone();
    let mut bought = Vec::new();
    loop {
        let shrine = game.shrine();
        let open: Vec<String> = shrine
            .upgrades
            .iter()
            .filter(|(_, u)| u.affordable && u.problem.is_none())
            .map(|(id, _)| id.clone())
            .collect();
        if open.is_empty() {
            break;
        }
        // The middle first, which everybody buys.
        let id = if open.iter().any(|id| id == "blessing") {
            "blessing".to_owned()
        } else {
            open[dice.below(open.len())].clone()
        };
        game.dispatch_quickly(&Action::BuyUpgrade {
            upgrade: id.clone(),
        })
        .unwrap();
        bought.push(id);
    }
    game.dispatch(Action::StartRun {
        map: "first".to_owned(),
    })
    .unwrap();
    bought.sort();
    (game, bought)
}

struct Try {
    game: Game,
    bought: Vec<String>,
    found: Found,
}

fn round(
    data: &GameData,
    tries: Vec<Try>,
    rules: Rules,
    seconds: f64,
    heat: f64,
    seed: u64,
) -> Vec<Try> {
    let threads = 15usize;
    let each = (threads / tries.len().max(1)).max(1);
    let mut done: Vec<Try> = Vec::new();
    let mut left = tries;
    while !left.is_empty() {
        let part: Vec<Try> = left.drain(..left.len().min(threads)).collect();
        let part: Vec<Try> = std::thread::scope(|scope| {
            let all: Vec<_> = part
                .into_iter()
                .enumerate()
                .map(|(i, t)| {
                    scope.spawn(move || {
                        let effort = Effort {
                            time: Duration::from_secs_f64(seconds),
                            threads: each,
                            heat,
                            seed: seed + i as u64,
                        };
                        let found = search(
                            data,
                            &t.game,
                            std::slice::from_ref(&t.found.plan),
                            rules,
                            effort,
                        );
                        Try { found, ..t }
                    })
                })
                .collect();
            all.into_iter().map(|t| t.join().unwrap()).collect()
        });
        done.extend(part);
    }
    done.sort_by(|a, b| b.found.score.worth.total_cmp(&a.found.score.worth));
    done
}

fn main() {
    let data = hex_sim::load_data(Path::new("data")).unwrap();
    let args: Vec<String> = std::env::args().collect();
    let player = args[1].as_str();
    let runs: u32 = args[2].parse().unwrap();
    let speed: f64 = args[3].parse().unwrap();
    let seed: u64 = args[4].parse().unwrap();
    let mut dice = Dice(seed * 7919 + 13);
    for _ in 0..9 {
        dice.below(2);
    }
    let mut game = Game::new(data.clone(), "first", data.maps["first"].seed).unwrap();
    let mut total = 0.0;
    let mut relics = 0;
    let mut last: Vec<Action> = Vec::new();
    for run in 1..=runs {
        let look = match player {
            "always" => 1,
            "minute" => MINUTE,
            _ if run <= 3 => MINUTE,
            _ => 30 * MINUTE,
        };
        let rules = Rules {
            look,
            longest: 24 * HOUR,
            shortest: 0,
            goal: 0,
        };
        let seeded = |game: &Game| -> Found {
            let mut plans: Vec<_> = [
                (0.5, Taste::default()),
                (0.02, Taste::SHARP),
                (0.1, Taste::SHARP),
            ]
            .iter()
            .map(|(s, t)| simple_plan(&data, game, *s, *t, 5 * HOUR))
            .collect();
            plans.push(last.clone());
            let all = plans.into_iter().map(|p| {
                let (score, plan) = follow(&data, game, &p, rules, None);
                Found {
                    score,
                    plan,
                    tried: 0,
                }
            });
            all.max_by(|a, b| a.score.worth.total_cmp(&b.score.worth))
                .unwrap()
        };
        let mut tries = Vec::new();
        if run == 1 {
            let found = seeded(&game);
            tries.push(Try {
                game: game.clone(),
                bought: vec![],
                found,
            });
        } else {
            let mut seen = std::collections::BTreeSet::new();
            let mut baskets = Vec::new();
            for _ in 0..400 {
                if baskets.len() >= 60 {
                    break;
                }
                let (game, bought) = basket(&game, &mut dice);
                if seen.insert(bought.clone()) {
                    baskets.push((game, bought));
                }
            }
            let share = baskets.len().div_ceil(15);
            tries = std::thread::scope(|scope| {
                let seeded = &seeded;
                let all: Vec<_> = baskets
                    .chunks(share)
                    .map(|part| {
                        scope.spawn(move || {
                            part.iter()
                                .map(|(game, bought)| Try {
                                    game: game.clone(),
                                    bought: bought.clone(),
                                    found: seeded(game),
                                })
                                .collect::<Vec<_>>()
                        })
                    })
                    .collect();
                all.into_iter().flat_map(|t| t.join().unwrap()).collect()
            });
            tries = round(&data, tries, rules, 4.0 * speed, 0.01, seed);
            tries.truncate(15);
            tries = round(&data, tries, rules, 12.0 * speed, 0.01, seed + 50);
            tries.truncate(3);
        }
        tries = round(&data, tries, rules, 25.0 * speed, 0.01, seed + 100);
        tries.truncate(1);
        tries = round(&data, tries, rules, 25.0 * speed, 0.003, seed + 200);
        let Try {
            game: begin,
            bought,
            found,
        } = tries.remove(0);
        let p = picture(&data, &begin, &found, rules);
        total += found.score.ticks as f64 / HOUR as f64;
        relics += found.score.relics;
        let mut count: BTreeMap<&str, u32> = BTreeMap::new();
        for id in &bought {
            *count.entry(id).or_default() += 1;
        }
        println!(
            "run {run}: {} relics after {:.2} h ({:.1}/h; {relics} in {total:.1} h), castle {}, {} tiles, {} ruins, {} purchases, boosters {:.2} +{:.0}%, bought {count:?}, {:?}",
            found.score.relics,
            found.score.ticks as f64 / HOUR as f64,
            found.score.rate,
            p.core,
            p.claims,
            p.ruins,
            p.times.len(),
            p.boosters.near,
            p.boosters.percent,
            p.buildings
        );
        game = prove(&data, &begin, &found, rules).unwrap();
        last = found.plan.clone();
        game.dispatch(Action::SetSail).unwrap();
    }
}
