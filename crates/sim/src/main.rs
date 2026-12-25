use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::process::ExitCode;
use std::time::Instant;

use hex_core::{Action, Game, GameData, Hex, Map, Replay, generate, unpack};
use hex_sim::bots::Boosters;
use hex_sim::{bots, play_runs};

const USAGE: &str = "usage: hex-sim <command>, from the project folder

  check [data folder]     validate the game data
  map <id> [seed]...      print a map, by default with its own seed
  islands <id>            list the first good layouts of a map, for its
                          `seed` and `later_seeds`
  replay <file> [data folder]
                          play a replay, or the run in an exported save, and
                          print the end state
  record <data folder> <map> <seed> <choices> <actions> [runs]
                          print a random replay, of the last run
  report [folder]         let the bots play, and write reports/pacing.md; with
                          a folder, also write what they did as Parquet files
                          use `cargo run --release`
  upgrades                measure how much time each upgrade saves, and write
                          reports/upgrades.md; use `cargo run --release`
  deep                    the same for the upgrades that make prices grow more
                          slowly, in short and long runs; writes reports/deep.md
  news                    list what is new in each run for a player who looks in
                          every 30 minutes, and write reports/news.md; use
                          `cargo run --release`
  bench                   time 30 simulated days; use `cargo run --release`";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match args[..] {
        ["check"] => check("data"),
        ["check", dir] => check(dir),
        ["bench"] => bench(),
        ["upgrades"] => upgrades(),
        ["deep"] => deep(),
        ["news"] => news(),
        ["report"] => report(None),
        ["report", folder] => report(Some(folder)),
        ["record", dir, map, seed, choices, actions] => {
            record(dir, map, seed, choices, actions, "1")
        }
        ["record", dir, map, seed, choices, actions, runs] => {
            record(dir, map, seed, choices, actions, runs)
        }
        ["replay", file] => replay(file, "data"),
        ["replay", file, dir] => replay(file, dir),
        ["map", id, ref seeds @ ..] => print_maps(id, seeds),
        ["islands", id] => islands(id),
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

fn number<T: std::str::FromStr>(text: &str) -> Result<T, String> {
    text.parse()
        .map_err(|_| format!("error: `{text}` is not a valid number"))
}

fn record(
    dir: &str,
    map: &str,
    seed: &str,
    choices: &str,
    actions: &str,
    runs: &str,
) -> Result<(), String> {
    let data = load(dir)?;
    let game = play_runs(
        &data,
        map,
        number(seed)?,
        number(choices)?,
        number(actions)?,
        number(runs)?,
    )
    .map_err(|e| format!("error: {e}"))?;
    println!("{}", game.replay().to_json());
    Ok(())
}

fn replay(file: &str, dir: &str) -> Result<(), String> {
    let text = fs::read_to_string(file).map_err(|e| format!("error: {file}: {e}"))?;
    let data = load(dir)?;
    let is_json = text.trim_start().starts_with('{');
    let replay = if is_json && text.contains("\"meta\"") {
        Game::load(data.clone(), &text).map(|game| game.replay())
    } else if is_json {
        Replay::from_json(&text)
    } else {
        unpack(&text)
            .and_then(|json| Game::load(data.clone(), &json))
            .map(|game| game.replay())
    }
    .map_err(|e| format!("error: {e}"))?;
    let source = data.clone();
    let game = replay.play(data).map_err(|e| format!("error: {e}"))?;
    if !replay.matches(&game) {
        println!("warning: it ends differently now, so the rules or numbers have changed");
    }
    let run = game.view();
    println!("tick {}, state hash {}", run.tick, game.state_hash());
    for ((name, stock), (_, cap)) in run.stock.each().into_iter().zip(run.cap.each()) {
        println!("{name} {stock} of {cap}");
    }
    let boosters = Boosters::of(&source, &run.tiles);
    println!(
        "{:.1} boosters next to each producer, +{:.0}%",
        boosters.near, boosters.percent
    );
    for (tile, view) in run.tiles {
        if let Some(b) = view.building {
            println!("  {tile}: {} level {}", b.building, b.level);
        }
    }
    Ok(())
}

fn report(folder: Option<&str>) -> Result<(), String> {
    let report = hex_sim::report::write(&load("data")?, "first", 2 * bots::DAY);
    let failed = |e: std::io::Error| format!("error: {e}");
    fs::create_dir_all("reports").map_err(failed)?;
    fs::write("reports/pacing.md", &report.text).map_err(failed)?;
    if let Some(folder) = folder {
        fs::create_dir_all(folder).map_err(failed)?;
        report
            .write_parquet(Path::new(folder))
            .map_err(|e| format!("error: {e}"))?;
    }
    println!("{}", report.text);
    Ok(())
}

fn news() -> Result<(), String> {
    let text = hex_sim::news::write(&load("data")?, "first");
    let failed = |e: std::io::Error| format!("error: {e}");
    fs::create_dir_all("reports").map_err(failed)?;
    fs::write("reports/news.md", &text).map_err(failed)?;
    println!("{text}");
    Ok(())
}

fn upgrades() -> Result<(), String> {
    let text = hex_sim::value::write(&load("data")?, "first", 8 * bots::HOUR);
    show("reports/upgrades.md", &text)
}

fn deep() -> Result<(), String> {
    let text = hex_sim::value::deep(&load("data")?, "first", 48 * bots::HOUR);
    show("reports/deep.md", &text)
}

fn show(report: &str, text: &str) -> Result<(), String> {
    let failed = |e: std::io::Error| format!("error: {e}");
    fs::create_dir_all("reports").map_err(failed)?;
    fs::write(report, text).map_err(failed)?;
    println!("{text}");
    Ok(())
}

/// Times two days on a map with a building on every tile that takes one.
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
    let ticks = 2 * 24 * 60 * 60 * 10;
    let start = Instant::now();
    game.advance(ticks);
    let time = start.elapsed();
    println!(
        "2 days with {buildings} buildings: {:.1} ms",
        time.as_secs_f64() * 1000.0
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
        .map(|s| number(s))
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

fn islands(id: &str) -> Result<(), String> {
    let data = load("data")?;
    let spec = data
        .maps
        .get(id)
        .ok_or_else(|| format!("error: there is no map called `{id}`"))?;
    println!("good: {:?}", hex_sim::islands::good(&data, id, 40));
    let used = std::iter::once(&spec.seed).chain(&spec.later_seeds);
    for &seed in used {
        if let Some(problem) = hex_sim::islands::problem(&data, id, seed) {
            println!("{seed}, used now: {problem}");
        }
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
