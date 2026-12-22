//! Proves that Clippy rejects floats in `core`, by linting a throwaway crate
//! that uses core's own lint settings.

use std::fs;
use std::process::Command;

use crate::{Result, root};

/// One item per line. Clippy must reject every one.
const REJECTED: &[&str] = &[
    "pub fn argument(_: f64) {}",
    "pub fn argument_32(_: f32) {}",
    "pub struct Field(pub Option<f64>);",
    "pub fn cast(x: i64) -> bool { (x as f64) > 0.0 }",
    "pub fn parse(s: &str) -> bool { s.parse::<f64>().is_ok() }",
    "pub fn inferred_arithmetic() -> bool { 1.5 * 2.0 > 1.0 }",
    "pub fn literal_to_integer() -> i64 { 1.5 as i64 }",
];

/// Clippy must accept this, or the probe proves nothing.
const ACCEPTED: &str = "pub fn integer(x: i64) -> i64 { x * 3 / 2 }";

pub fn run() -> Result {
    let core = root().join("crates/core");
    let read = |file: &str| fs::read_to_string(core.join(file)).map_err(|e| format!("{file}: {e}"));
    let manifest: toml::Table = read("Cargo.toml")?
        .parse()
        .map_err(|e| format!("Cargo.toml: {e}"))?;
    let clippy_config = read("clippy.toml")?;
    let lints = manifest.get("lints").ok_or("core has no [lints]")?;

    // The empty [workspace] keeps the probe out of ours.
    let mut probe = toml::toml! {
        [package]
        name = "float-probe"
        edition = "2024"
        [workspace]
    };
    probe.insert("lints".to_owned(), lints.clone());

    let dir = root().join("target/float-probe");
    let source = format!("{ACCEPTED}\n{}\n", REJECTED.join("\n"));
    fs::create_dir_all(dir.join("src"))
        .and_then(|()| fs::write(dir.join("Cargo.toml"), probe.to_string()))
        .and_then(|()| fs::write(dir.join("clippy.toml"), clippy_config))
        .and_then(|()| fs::write(dir.join("src/lib.rs"), source))
        .map_err(|e| format!("can't write the probe: {e}"))?;

    let output = Command::new("cargo")
        .args(["clippy", "--quiet", "--message-format=short"])
        .current_dir(&dir)
        .env("CARGO_TARGET_DIR", dir.join("target"))
        .output()
        .map_err(|e| format!("can't run cargo: {e}"))?;
    let report = String::from_utf8_lossy(&output.stderr);

    // Lint errors read "src/lib.rs:2:20: error: ..."; compiler errors have a code.
    let flagged = |line: usize| {
        let prefix = format!("src/lib.rs:{line}:");
        report
            .lines()
            .any(|l| l.starts_with(&prefix) && l.contains(": error: "))
    };
    if report.contains("error[") || flagged(1) {
        return Err(format!("the probe itself is broken:\n{report}"));
    }
    for (index, item) in REJECTED.iter().enumerate() {
        if !flagged(index + 2) {
            return Err(format!("Clippy accepted `{item}`:\n{report}"));
        }
    }
    Ok(())
}
