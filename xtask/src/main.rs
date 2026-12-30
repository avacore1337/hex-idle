//! Project tasks. Run with `cargo xtask <task>`.

mod float_probe;
mod profile;
mod tables;
mod verified;
mod verify;
mod wiki;

use std::path::Path;
use std::process::ExitCode;

const USAGE: &str = "usage: cargo xtask <task>

  verify            run every check
  verify rust|web   run half of them, as GitHub does on two computers
  verified          fail if something staged hasn't passed verify
  tables            regenerate tables.toml
  tables --check    fail if tables.toml is out of date
  tables <folder>   the same for a copy of the data, to try other numbers
  keep <name>       keep today's numbers, for the wiki page to compare with
  profile <what>    show where the time goes: page, bot, search or time";

type Result<T = ()> = std::result::Result<T, String>;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask is inside the workspace")
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match args[..] {
        ["verify"] => verify::run(verify::Part::All),
        ["verify", "rust"] => verify::run(verify::Part::Rust),
        ["verify", "web"] => verify::run(verify::Part::Web),
        ["verified"] => verified::check(),
        ["tables"] => tables::write(),
        ["tables", "--check"] => tables::check(),
        ["tables", folder] => tables::write_in(Path::new(folder)),
        ["keep", name] => wiki::keep(name),
        ["profile", ref what @ ..] => profile::run(what),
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
