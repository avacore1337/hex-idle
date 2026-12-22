//! Every check a ticket must pass.

use std::process::Command;
use std::time::Instant;

use crate::{Result, float_probe, root, tables};

type Step = (&'static str, fn() -> Result);

pub fn run() -> Result {
    let steps: [Step; 6] = [
        ("formatting", || cargo("fmt --all --check")),
        ("clippy", || {
            cargo("clippy --quiet --locked --workspace --all-targets -- -D warnings")
        }),
        ("floats are rejected in core", float_probe::run),
        ("cost tables are up to date", tables::check),
        ("tests", || cargo("test --quiet --locked --workspace")),
        ("wasm build", || {
            cargo("build --quiet --locked --package hex-wasm --target wasm32-unknown-unknown")
        }),
    ];

    // Run everything, so that one failure doesn't hide another.
    let mut summary = String::new();
    let mut failed = false;
    for (name, step) in steps {
        println!("== {name}");
        let start = Instant::now();
        let result = step();
        if let Err(error) = &result {
            eprintln!("{error}");
            failed = true;
        }
        let status = if result.is_ok() { "ok    " } else { "FAILED" };
        let seconds = start.elapsed().as_secs_f32();
        summary += &format!("{status} {seconds:5.1}s  {name}\n");
    }
    println!("\n{summary}");
    if failed {
        Err("verify failed".to_owned())
    } else {
        Ok(())
    }
}

fn cargo(args: &str) -> Result {
    let status = Command::new("cargo")
        .args(args.split(' '))
        .current_dir(root())
        .status()
        .map_err(|e| format!("can't run cargo: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("`cargo {args}` failed"))
    }
}
