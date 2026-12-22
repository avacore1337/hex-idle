use std::path::PathBuf;
use std::process::ExitCode;

/// Usage: hex-sim [data folder]
fn main() -> ExitCode {
    let dir = std::env::args_os()
        .nth(1)
        .map_or_else(|| PathBuf::from("data"), PathBuf::from);
    match hex_sim::load_data(&dir) {
        Ok(data) => {
            let names: Vec<_> = data.buildings.values().map(|b| b.name.as_str()).collect();
            println!("Data is valid. Buildings: {}", names.join(", "));
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
