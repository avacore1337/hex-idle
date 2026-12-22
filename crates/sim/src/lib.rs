//! Native tools around the simulation.

use std::fs;
use std::path::Path;

use hex_core::{DataError, DataFiles, GameData};

/// Loads game data from a folder at runtime.
pub fn load_data(dir: &Path) -> Result<GameData, DataError> {
    let read = |file: &str| {
        let path = dir.join(file);
        fs::read_to_string(&path)
            .map_err(|e| DataError::new(file, "", format!("can't read {}: {e}", path.display())))
    };
    GameData::parse(DataFiles {
        economy: &read(DataFiles::ECONOMY)?,
        terrain: &read(DataFiles::TERRAIN)?,
        maps: &read(DataFiles::MAPS)?,
        buildings: &read(DataFiles::BUILDINGS)?,
        costs: &read(DataFiles::COSTS)?,
        tables: &read(DataFiles::TABLES)?,
    })
}
