//! The browser build. The `wasm-bindgen` API comes with ticket 5.

use hex_core::{DataError, DataFiles, GameData};

const FILES: DataFiles = DataFiles {
    economy: include_str!("../../../data/economy.toml"),
    terrain: include_str!("../../../data/terrain.toml"),
    maps: include_str!("../../../data/maps.toml"),
    buildings: include_str!("../../../data/buildings.toml"),
    costs: include_str!("../../../data/costs.toml"),
    tables: include_str!("../../../data/tables.toml"),
};

/// Parses the game data that is built into the binary.
pub fn embedded_data() -> Result<GameData, DataError> {
    GameData::parse(FILES)
}

#[cfg(test)]
mod tests {
    #[test]
    fn embedded_data_is_valid() {
        super::embedded_data().unwrap();
    }
}
