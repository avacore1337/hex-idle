//! Where the time goes: `cargo xtask profile <what>`. Prints the functions that
//! take most of it, and draws a flame graph.

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fs::{self, File};
use std::hint::black_box;
use std::path::Path;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use hex_core::{Game, GameData, Preset};
use hex_sim::bots::{self, HOUR, Plan, Presence, Sailing, Style, Taste};
use hex_sim::search::{self, Effort, Rules};
use pprof::{ProfilerGuardBuilder, Report, Symbol};

const USAGE: &str = "usage: cargo xtask profile <what>

  page      what the page asks for at every update, on a full map
  bot       a simple bot that plays for 12 hours
  search    the bot that searches for the best plan
  time      a day that passes on a full map";

const TIME: Duration = Duration::from_secs(10);
/// Not a round number, so that it doesn't keep step with anything.
const LOOKS_PER_SECOND: i32 = 997;
const FOLDER: &str = "target/profile";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [what] = &args[..] else {
        return Err(USAGE.into());
    };
    let data = hex_sim::load_data(Path::new("data"))?;
    let ((report, seconds), count, unit) = match what.as_str() {
        "page" => {
            let mut game = full_map(&data)?;
            let update = || {
                black_box(serde_json::to_string(&game.advance(1))).expect("it is valid JSON");
                black_box(serde_json::to_string(&game.view())).expect("it is valid JSON");
                black_box(serde_json::to_string(&game.tutorial())).expect("it is valid JSON");
            };
            repeat(update, "updates")?
        }
        "bot" => {
            let plan = Plan {
                style: Style::Planner { storage: 0.3 },
                buys_levels: false,
                presence: Presence::Always,
                sailing: Sailing::Every(3 * HOUR),
                ticks: 12 * HOUR,
            };
            let play = || drop(black_box(bots::play(&data, "first", plan)));
            repeat(play, "games of 12 hours")?
        }
        "search" => {
            let start = search::start(&data, "first", &[], 0);
            let plan = search::simple_plan(&data, &start, 0.02, Taste::SHARP, 6 * HOUR);
            let effort = Effort {
                time: TIME,
                threads: 1,
                heat: 0.01,
                seed: 1,
            };
            let mut tried = 0;
            let search = || {
                tried = search::search(&data, &start, &[plan], Rules::ALWAYS, effort).tried;
            };
            (watch(search)?, tried, "plans")
        }
        "time" => {
            let mut game = full_map(&data)?;
            repeat(|| drop(black_box(game.advance(864_000))), "days")?
        }
        _ => return Err(USAGE.into()),
    };

    let rate = count as f64 / seconds;
    println!("{what}: {rate:.2} {unit} per second, on one thread\n");
    print(&report);
    fs::create_dir_all(FOLDER)?;
    let path = format!("{FOLDER}/{what}.svg");
    report.flamegraph(File::create(&path)?)?;
    println!("\nFlame graph, for the browser: {path}");
    Ok(())
}

/// Every piece of land has a building.
fn full_map(data: &GameData) -> Result<Game, Box<dyn Error>> {
    let presets = Preset::parse_all(&fs::read_to_string("data/dev/presets.toml")?)?;
    let preset = presets.get("everything_built").ok_or("no such preset")?;
    Ok(preset.start(data.clone())?)
}

/// What was seen, and how many seconds it took.
type Watched = (Report, f64);

/// Also gives how often it was done.
fn repeat(
    mut act: impl FnMut(),
    unit: &'static str,
) -> Result<(Watched, u64, &'static str), pprof::Error> {
    let mut count = 0;
    let watched = watch(|| {
        let start = Instant::now();
        while start.elapsed() < TIME {
            act();
            count += 1;
        }
    })?;
    Ok((watched, count, unit))
}

fn watch(act: impl FnOnce()) -> Result<Watched, pprof::Error> {
    // Looking while one of these runs could make it wait for itself.
    let guard = ProfilerGuardBuilder::default()
        .frequency(LOOKS_PER_SECOND)
        .blocklist(&["libgcc", "vdso"])
        .build()?;
    let start = Instant::now();
    act();
    let seconds = start.elapsed().as_secs_f64();
    Ok((guard.report().build()?, seconds))
}

/// Only our own functions. What they call from elsewhere, such as making room
/// in memory, counts as theirs.
fn print(report: &Report) {
    let mut own: BTreeMap<String, isize> = BTreeMap::new();
    let mut total: BTreeMap<String, isize> = BTreeMap::new();
    let mut all = 0;
    for (stack, &looks) in &report.data {
        all += looks;
        // From the innermost to the outermost.
        let ours: Vec<String> = stack.frames.iter().flatten().filter_map(ours).collect();
        if let Some(innermost) = ours.first() {
            *own.entry(innermost.clone()).or_default() += looks;
        }
        // One that calls itself still counts once.
        for name in ours.into_iter().collect::<BTreeSet<_>>() {
            *total.entry(name).or_default() += looks;
        }
    }
    let share = |looks: isize| 100.0 * looks as f64 / all.max(1) as f64;
    let mut rows: Vec<(String, isize)> = total.into_iter().collect();
    rows.sort_by_key(|(name, looks)| (-own.get(name).unwrap_or(&0), -looks));
    println!("itself   with what it calls");
    for (name, looks) in rows.into_iter().take(20) {
        let itself = share(own.get(&name).copied().unwrap_or(0));
        println!("{itself:5.1}%  {:5.1}%  {name}", share(looks));
    }
    println!("\n{all} looks");
}

/// The file and the name, if it is a function of ours. A closure counts as the
/// function that it is in, which comes later in the stack.
fn ours(symbol: &Symbol) -> Option<String> {
    let path = symbol.filename.as_ref()?;
    let file = path.file_name()?.to_string_lossy();
    let folder = path.parent()?;
    let is_ours = ["crates/core/src", "crates/sim/src"]
        .iter()
        .any(|f| folder.ends_with(f));
    let name = symbol.name();
    // Without the types that it was made for.
    let name = name.split('<').next().filter(|name| !name.is_empty())?;
    (is_ours && !name.starts_with('{')).then(|| format!("{file}: {name}"))
}
