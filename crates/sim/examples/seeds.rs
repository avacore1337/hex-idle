//! How fast each of a map's layouts is, played as a first run and as a later one.
//!
//! `cargo run --release -p hex-sim --example seeds -- [how many]`

use std::path::Path;
use std::thread;

use hex_core::GameData;
use hex_sim::bots::{HOUR, Log, MINUTE, Plan, Presence, Sailing, Style, play};
use hex_sim::{islands, load_data};

fn main() {
    let count = std::env::args().nth(1).and_then(|n| n.parse().ok());
    let data = load_data(Path::new("data")).unwrap();
    let seeds = islands::good(&data, "first", count.unwrap_or(24));
    println!("seed | minutes to 1, 2, 3, 4, 6, 8 relics | relics after 8 h");
    thread::scope(|scope| {
        let playing: Vec<_> = seeds
            .into_iter()
            .map(|seed| {
                let mut data = data.clone();
                data.maps.get_mut("first").unwrap().seed = seed;
                (seed, scope.spawn(move || run(&data)))
            })
            .collect();
        for (seed, bot) in playing {
            let log = bot.join().unwrap();
            let times: Vec<String> = [1, 2, 3, 4, 6, 8]
                .iter()
                .map(|&relics| {
                    let first = log.samples.iter().find(|s| s.relics >= relics);
                    first.map_or("–".to_owned(), |s| (s.tick / MINUTE).to_string())
                })
                .collect();
            let end = log.samples.last().map_or(0, |s| s.relics);
            println!("{seed:4} | {} | {end}", times.join(", "));
        }
    });
}

fn run(data: &GameData) -> Log {
    let plan = Plan {
        style: Style::Planner { storage: 0.5 },
        buys_levels: false,
        presence: Presence::Always,
        sailing: Sailing::Never,
        ticks: 8 * HOUR,
    };
    play(data, "first", plan)
}
