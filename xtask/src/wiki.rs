//! Keeps today's numbers, so that the wiki page can compare them with later ones.

use std::fs;

use hex_core::{DataFiles, Wiki};

use crate::tables::read;
use crate::{Result, root};

const KEPT: &str = "web/src/wiki/versions";

/// The page shows the versions by name, and the last one is what it compares
/// with at first. So names start with the date.
pub fn keep(name: &str) -> Result {
    let data = root().join("data");
    let file = |file| read(&data, file);
    let wiki = Wiki::new(DataFiles {
        economy: &file(DataFiles::ECONOMY)?,
        terrain: &file(DataFiles::TERRAIN)?,
        maps: &file(DataFiles::MAPS)?,
        buildings: &file(DataFiles::BUILDINGS)?,
        upgrades: &file(DataFiles::UPGRADES)?,
        costs: &file(DataFiles::COSTS)?,
        tables: &file(DataFiles::TABLES)?,
    })
    .map_err(|e| e.to_string())?;
    let text = serde_json::to_string(&wiki).map_err(|e| e.to_string())?;
    let path = root().join(KEPT).join(format!("{name}.json"));
    if path.exists() {
        return Err(format!("{} already exists", path.display()));
    }
    fs::write(&path, text + "\n").map_err(|e| format!("can't write {}: {e}", path.display()))
}
