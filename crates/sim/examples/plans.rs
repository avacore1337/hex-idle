//! The best plan for a few starts: `plans <seconds> <heat> [start]`. 0.01 is a
//! good heat. Run it from the root of the project, with `--release`.
mod shared;
use hex_sim::bots::{HOUR, Taste};
use hex_sim::search::*;
use std::path::Path;
use std::time::Duration;

fn main() {
    let data = hex_sim::load_data(Path::new("data")).unwrap();
    let args: Vec<String> = std::env::args().collect();
    let secs: u64 = args[1].parse().unwrap();
    let heat: f64 = args[2].parse().unwrap();
    let only = args.get(3).map(|s| s.parse::<usize>().unwrap());
    let cases = shared::cases();
    let rules = Rules::ALWAYS;
    for (index, (name, upgrades, sailed)) in cases.iter().enumerate() {
        if only.is_some_and(|only| only != index) {
            continue;
        }
        let begin = start(&data, "first", upgrades, *sailed);
        let from: Vec<_> = [
            (0.5, Taste::default()),
            (0.02, Taste::SHARP),
            (0.1, Taste::SHARP),
        ]
        .iter()
        .map(|(s, t)| simple_plan(&data, &begin, *s, *t, 8 * HOUR))
        .collect();
        for plan in &from {
            let (s, _) = follow(&data, &begin, plan, rules, None);
            println!(
                "  simple: {} relics after {:.2} h, {:.2}/h",
                s.relics,
                s.ticks as f64 / HOUR as f64,
                s.rate
            );
        }
        let found = search(
            &data,
            &begin,
            &from,
            rules,
            Effort {
                time: Duration::from_secs(secs),
                threads: 15,
                heat,
                seed: 1,
            },
        );
        match prove(&data, &begin, &found, rules) {
            Ok(_) => println!("  proven"),
            Err(e) => println!("  WRONG {e}"),
        }
        let p = picture(&data, &begin, &found, rules);
        println!(
            "{name}: {} relics after {:.2} h, {:.2}/h, {} tried",
            found.score.relics,
            found.score.ticks as f64 / HOUR as f64,
            found.score.rate,
            found.tried
        );
        println!(
            "  castle {}, {} tiles, {} ruins, boosters {:.2} +{:.0}%, {:?}",
            p.core, p.claims, p.ruins, p.boosters.near, p.boosters.percent, p.buildings
        );
    }
}
