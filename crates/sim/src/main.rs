use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::ExitCode;
use std::time::Instant;

use hex_core::{Action, Game, GameData, Hex, Map, generate};

const USAGE: &str = "usage: hex-sim <command>, from the project folder

  check [data folder]     validate the game data
  map <id> [seed]...      print a map, by default with its own seed
  bench                   time 30 simulated days; use `cargo run --release`";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match args[..] {
        ["check"] => check("data"),
        ["check", dir] => check(dir),
        ["bench"] => bench(),
        ["map", id, ref seeds @ ..] => print_maps(id, seeds),
        _ => Err(USAGE.to_owned()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn load(dir: &str) -> Result<GameData, String> {
    hex_sim::load_data(Path::new(dir)).map_err(|e| format!("error: {e}"))
}

fn check(dir: &str) -> Result<(), String> {
    load(dir)?;
    println!("{dir} is valid");
    Ok(())
}

/// Times 30 days on a map with a building on every tile that takes one.
fn bench() -> Result<(), String> {
    let data = load("data")?;
    let seed = data.maps["first"].seed;
    let mut game = Game::new(data.clone(), "first", seed).map_err(|e| e.to_string())?;
    // Buy whatever is affordable, for a day.
    for _ in 0..24 * 60 {
        game.advance(600);
        for (tile, view) in game.tiles() {
            let _ = game.dispatch(Action::Claim { tile });
            for (id, building) in &data.buildings {
                if building.terrain.contains(&view.terrain) {
                    let building = id.clone();
                    let _ = game.dispatch(Action::Build { tile, building });
                }
            }
            let _ = game.dispatch(Action::Upgrade { tile });
        }
    }
    let tiles = game.tiles();
    let buildings = tiles.values().filter(|t| t.building.is_some()).count();
    let ticks = 30 * 24 * 60 * 60 * 10;
    let start = Instant::now();
    game.advance(ticks);
    let time = start.elapsed();
    println!(
        "30 days with {buildings} buildings: {} ms",
        time.as_millis()
    );
    Ok(())
}

fn print_maps(id: &str, seeds: &[&str]) -> Result<(), String> {
    let data = load("data")?;
    let spec = data
        .maps
        .get(id)
        .ok_or_else(|| format!("error: there is no map called `{id}`"))?;
    let mut seeds = seeds
        .iter()
        .map(|s| s.parse().map_err(|_| format!("error: `{s}` is not a seed")))
        .collect::<Result<Vec<u32>, _>>()?;
    if seeds.is_empty() {
        seeds.push(spec.seed);
    }
    for seed in seeds {
        let map = generate(spec, seed);
        println!("{id}, seed {seed}\n\n{}", draw(&map));
        println!("{} tiles are cut off by water\n", cut_off(&map, &data));
    }

    let mut counts = BTreeMap::new();
    for terrain in generate(spec, spec.seed).values() {
        *counts.entry(terrain.clone()).or_insert(0) += 1;
    }
    println!("## core");
    for (terrain, count) in counts {
        println!(
            "{} {} ×{count}",
            short(&terrain),
            data.terrain[&terrain].name
        );
    }
    Ok(())
}

/// How many claimable tiles can't be reached because blocked ones surround them.
fn cut_off(map: &Map, data: &GameData) -> usize {
    let open = |hex: &Hex| map.get(hex).is_some_and(|t| !data.terrain[t].blocked);
    let mut reached = BTreeSet::from([Hex::CENTRE]);
    let mut queue = vec![Hex::CENTRE];
    while let Some(hex) = queue.pop() {
        for next in hex.neighbours() {
            if open(&next) && reached.insert(next) {
                queue.push(next);
            }
        }
    }
    map.keys()
        .filter(|h| open(h) && !reached.contains(h))
        .count()
}

/// The first two letters of a terrain id, or the initials of two words.
fn short(terrain: &str) -> String {
    match terrain.split_once('_') {
        Some((first, second)) => first
            .chars()
            .take(1)
            .chain(second.chars().take(1))
            .collect(),
        None => terrain.chars().take(2).collect(),
    }
}

/// Rows are `r`. Each row is shifted half a tile from the one above.
fn draw(map: &Map) -> String {
    let column = |hex: &Hex| 2 * hex.q + hex.r;
    let left = map.keys().map(column).min().unwrap_or(0);
    let mut rows: BTreeMap<i32, BTreeMap<i32, String>> = BTreeMap::new();
    for (hex, terrain) in map {
        let label = if *hex == Hex::CENTRE {
            "##".to_owned()
        } else {
            short(terrain)
        };
        rows.entry(hex.r)
            .or_default()
            .insert(column(hex) - left, label);
    }
    let mut out = String::new();
    for row in rows.values() {
        let mut next = 0;
        for (&column, label) in row {
            for _ in next..column {
                out.push_str("  ");
            }
            out.push_str(label);
            next = column + 1;
        }
        out.push('\n');
    }
    out
}
