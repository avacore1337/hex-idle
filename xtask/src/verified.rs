//! Remembers which files passed `verify`, so that nothing else gets committed.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use crate::{Result, root};

fn stamp() -> PathBuf {
    root().join("target/verified")
}

fn git(args: &[&str]) -> Command {
    let mut command = Command::new("git");
    command.current_dir(root()).args(args);
    command
}

fn output(command: &mut Command) -> Result<String> {
    let output = command
        .output()
        .map_err(|e| format!("can't run git: {e}"))?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).into_owned())
    }
}

/// A git tree of all files as they are now, without touching what is staged.
pub fn snapshot() -> Result<String> {
    let folder = root().join("target");
    fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    // A name of its own, so that a run that was killed can't block the next one.
    let index = folder.join(format!("verify-index-{}", std::process::id()));
    let tree = output(git(&["add", "--all"]).env("GIT_INDEX_FILE", &index))
        .and_then(|_| output(git(&["write-tree"]).env("GIT_INDEX_FILE", &index)));
    let _ = fs::remove_file(&index);
    tree
}

/// Call this after everything passed, with the snapshot from before.
pub fn remember(before: &str) -> Result {
    let args = ["diff", "--name-only", "--no-renames", before, &snapshot()?];
    let changed = output(&mut git(&args))?;
    if changed.lines().all(is_docs) {
        fs::write(stamp(), before).map_err(|e| e.to_string())
    } else {
        println!("files changed during the checks, so this doesn't count for a commit:\n{changed}");
        Ok(())
    }
}

/// Text for people, which no check looks at.
fn is_docs(file: &str) -> bool {
    file.ends_with(".md") || file.starts_with("docs/")
}

/// Fails if something staged differs from what passed the checks.
pub fn check() -> Result {
    let changed = |against: &str| -> Result<Vec<String>> {
        let args = ["diff", "--cached", "--name-only", "--no-renames", against];
        Ok(output(&mut git(&args))?
            .lines()
            .map(str::to_owned)
            .collect())
    };
    let mut files = changed("HEAD")?;
    files.retain(|file| !is_docs(file));
    if files.is_empty() {
        return Ok(());
    }
    // Without a stamp, or if git has cleaned up the tree, nothing has passed.
    if let Ok(tree) = fs::read_to_string(stamp())
        && let Ok(unchecked) = changed(&tree)
    {
        // Splitting work into several commits is fine, forgetting a file isn't.
        let mut left_out = unchecked.clone();
        left_out.retain(|file| !is_docs(file) && !files.contains(file));
        if !left_out.is_empty() {
            eprintln!(
                "note: passed the checks together with these, which aren't in this commit\n  {}",
                left_out.join("\n  ")
            );
        }
        files.retain(|file| unchecked.contains(file));
    }
    if files.is_empty() {
        return Ok(());
    }
    Err(format!(
        "not committed: these files haven't passed the checks as they are now\n  {}\nrun `cargo xtask verify` and commit again",
        files.join("\n  ")
    ))
}
