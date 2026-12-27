//! Every check a ticket must pass.

use std::fs::File;
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

use crate::{Result, float_probe, root, tables, verified};

type Step = (&'static str, fn() -> Result);

/// Groups run at the same time, and the steps in a group one after another.
/// Cargo locks its build folder, so steps that share one belong together.
const GROUPS: [&[Step]; 4] = [
    &[
        ("formatting", || cargo("fmt --all --check")),
        ("cost tables are up to date", tables::check),
        ("floats are rejected in core", float_probe::run),
        ("rules for Claude's commands", || {
            output(Command::new("python3").args(["-B", ".claude/hooks/test_check_bash.py"]))
                .map(drop)
        }),
    ],
    &[
        ("clippy", || {
            cargo("clippy --quiet --locked --workspace --all-targets -- -D warnings")
        }),
        // The line above includes the cheats, because hex-sim uses them.
        ("clippy, release build", || {
            cargo("clippy --quiet --locked --package hex-wasm -- -D warnings")
        }),
        ("clippy, dev build", || {
            cargo("clippy --quiet --locked --package hex-wasm --features dev -- -D warnings")
        }),
        ("clippy, profiler", || {
            cargo(
                "clippy --quiet --locked --package hex-sim --features profile --example profile -- -D warnings",
            )
        }),
        ("tests", || cargo("test --quiet --locked --workspace")),
    ],
    &[
        ("wasm build", || {
            wasm(
                "target/wasm",
                "cargo",
                "build --quiet --locked --package hex-wasm --target wasm32-unknown-unknown",
            )
        }),
        ("tests in wasm", || {
            check_node()?;
            wasm(
                "target/wasm",
                "wasm-pack",
                "test --node crates/wasm --locked",
            )
        }),
    ],
    &[("tests in wasm, dev build", || {
        check_node()?;
        wasm(
            "target/wasm-dev",
            "wasm-pack",
            "test --node crates/wasm --locked --features dev",
        )
    })],
];

/// These come after all others. Next to a compiler, pages load so slowly that
/// the browser tests time out.
const WEB: &[Step] = &[
    ("web packages", || {
        check_node()?;
        // npm writes the second file at the end of an install.
        let changed = |file| root().join(file).metadata().and_then(|m| m.modified()).ok();
        if changed("web/package-lock.json") <= changed("web/node_modules/.package-lock.json") {
            return Ok(());
        }
        wasm("target/wasm-web", "npm", "--prefix web ci")
    }),
    ("pictures match their recipes", || {
        output(Command::new("node").args(["web/art/render.mjs", "--check"])).map(drop)
    }),
    // Also builds the package that the type check needs.
    ("dev UI in the browser", || {
        wasm("target/wasm-web", "npm", "--prefix web test")
    }),
    ("web types", || {
        wasm("target/wasm-web", "npm", "--prefix web run typecheck")
    }),
];

/// GitHub runs the two halves on two computers. Only both together count for a
/// commit.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Part {
    All,
    Rust,
    Web,
}

pub fn run(part: Part) -> Result {
    let _turn = wait_for_turn()?;
    let start = Instant::now();
    let before = verified::snapshot()?;
    // Run everything, so that one failure doesn't hide another.
    let mut results: Vec<(&str, Duration, Result)> = Vec::new();
    if part != Part::Web {
        results.extend(thread::scope(|scope| -> Vec<_> {
            let groups = GROUPS.map(|group| scope.spawn(move || group.iter().map(time).collect()));
            groups
                .into_iter()
                .flat_map(|group| -> Vec<_> { group.join().expect("a step panicked") })
                .collect()
        }));
    }
    if part != Part::Rust {
        results.extend(WEB.iter().map(time));
    }

    for (name, time, result) in &results {
        let status = if result.is_ok() { "ok    " } else { "FAILED" };
        println!("{status} {:5.1}s  {name}", time.as_secs_f32());
    }
    println!("total  {:5.1}s", start.elapsed().as_secs_f32());
    for (name, _, result) in &results {
        if let Err(error) = result {
            eprintln!("\n== {name}\n{error}");
        }
    }
    if results.iter().any(|(_, _, result)| result.is_err()) {
        Err("verify failed".to_owned())
    } else if part == Part::All {
        verified::remember(&before)
    } else {
        println!("only half of the checks, so this doesn't count for a commit");
        Ok(())
    }
}

/// All copies of the repo share one lock. Two runs at once make the computer so
/// busy that the browser tests time out. It is free again when the file closes.
fn wait_for_turn() -> Result<File> {
    let folder = output(Command::new("git").args(["rev-parse", "--git-common-dir"]))?;
    let path = root().join(folder.trim()).join("verify.lock");
    let failed = |e| format!("can't lock {}: {e}", path.display());
    let file = File::create(&path).map_err(failed)?;
    if file.try_lock().is_err() {
        println!("waiting for the checks in another folder");
        file.lock().map_err(failed)?;
    }
    Ok(file)
}

fn time((name, step): &Step) -> (&'static str, Duration, Result) {
    let start = Instant::now();
    let result = step();
    (name, start.elapsed(), result)
}

fn cargo(args: &str) -> Result {
    output(Command::new("cargo").args(args.split(' '))).map(drop)
}

/// WASM has its own build folders, so that it can build next to the rest.
fn wasm(folder: &str, tool: &str, args: &str) -> Result {
    let mut command = Command::new(tool);
    output(
        command
            .args(args.split(' '))
            .env("CARGO_TARGET_DIR", root().join(folder)),
    )
    .map(drop)
}

/// Older versions fail with an error that doesn't mention the version.
fn check_node() -> Result {
    let version = output(Command::new("node").arg("--version"))?;
    let major = version.trim_start_matches('v').split('.').next();
    match major.and_then(|m| m.parse::<u32>().ok()) {
        Some(20..) => Ok(()),
        _ => Err(format!(
            "needs Node 20 or newer, but this is {}; run `nvm use`",
            version.trim()
        )),
    }
}

/// Runs a command and returns what it printed, as an error if it failed.
fn output(command: &mut Command) -> Result<String> {
    let output = command
        .current_dir(root())
        .output()
        .map_err(|e| format!("can't run {command:?}: {e}"))?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    if output.status.success() {
        Ok(stdout.into_owned())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        Err(format!("{stdout}{stderr}"))
    }
}
