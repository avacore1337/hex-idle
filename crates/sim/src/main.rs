use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::ExitCode;

use hex_core::{GameData, Hex, Map, generate};

const USAGE: &str = "usage: hex-sim <command>, from the project folder

  check [data folder]     validate the game data
  map <id> [seed]...      print a map, by default with its own seed";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match args[..] {
        ["check"] => check("data"),
        ["check", dir] => check(dir),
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
