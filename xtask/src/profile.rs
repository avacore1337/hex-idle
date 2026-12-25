//! Shows where the time goes. The work is done in `crates/sim/examples/profile.rs`.

use std::process::Command;

use crate::{Result, root};

const RUN: &str = "run --quiet --locked --profile profiling --package hex-sim --features profile --example profile --";

pub fn run(what: &[&str]) -> Result {
    let status = Command::new("cargo")
        .args(RUN.split(' '))
        .args(what)
        .current_dir(root())
        .status()
        .map_err(|e| format!("can't run cargo: {e}"))?;
    status
        .success()
        .then_some(())
        .ok_or_else(|| "nothing was measured".to_owned())
}
