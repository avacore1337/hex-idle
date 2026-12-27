//! The browser build: a thin layer over `hex_core::Game` that speaks JSON.

#[cfg(feature = "dev")]
mod dev;
mod names;

use hex_core::{
    Action, DataError, DataFiles, Game, GameData, Opened, Replay, Rescued, Saved, Wiki, pack,
    unpack,
};
use wasm_bindgen::prelude::*;

const FILES: DataFiles = DataFiles {
    economy: include_str!("../../../data/economy.toml"),
    terrain: include_str!("../../../data/terrain.toml"),
    maps: include_str!("../../../data/maps.toml"),
    buildings: include_str!("../../../data/buildings.toml"),
    upgrades: include_str!("../../../data/upgrades.toml"),
    costs: include_str!("../../../data/costs.toml"),
    tables: include_str!("../../../data/tables.toml"),
};

/// Parses the game data that is built into the binary.
pub fn embedded_data() -> Result<GameData, DataError> {
    GameData::parse(FILES)?.with_tutorial(include_str!("../../../data/tutorial.toml"))
}

/// All prices and numbers as JSON, for the wiki page. Needs no game.
#[wasm_bindgen]
pub fn wiki() -> Result<String, JsError> {
    Ok(serde_json::to_string(&Wiki::new(FILES)?)?)
}

/// The second part says what was saved if the save couldn't be loaded.
#[wasm_bindgen(js_name = Game)]
pub struct WasmGame(Game, Option<Rescued>);

impl From<Opened> for WasmGame {
    fn from(opened: Opened) -> WasmGame {
        WasmGame(opened.game, opened.rescued)
    }
}

#[wasm_bindgen(js_class = Game)]
impl WasmGame {
    /// Without a seed, the map uses its own.
    #[wasm_bindgen(constructor)]
    pub fn new(map: &str, seed: Option<u32>) -> Result<WasmGame, JsError> {
        let data = embedded_data()?;
        // An unknown map is reported by `Game::new`.
        let own_seed = data.maps.get(map).map_or(0, |spec| spec.seed);
        let game = Game::new(data, map, seed.unwrap_or(own_seed))?;
        Ok(WasmGame(game, None))
    }

    pub fn load(save: &str) -> Result<WasmGame, JsError> {
        Ok(WasmGame(Game::load(embedded_data()?, save)?, None))
    }

    /// Like `load`, but goes on with as much as possible of a save that can't
    /// be loaded, or a new game. `rescued` says what happened.
    pub fn open(save: &str, lifeline: Option<String>) -> Result<WasmGame, JsError> {
        Ok(Game::open(embedded_data()?, save, lifeline.as_deref()).into())
    }

    /// JSON, or `null` if nothing had to be rescued.
    pub fn rescued(&self) -> Result<String, JsError> {
        Ok(serde_json::to_string(&self.1)?)
    }

    /// Keep this next to the save, for `open`.
    pub fn lifeline(&self) -> String {
        self.0.lifeline()
    }

    /// A stored save as the text that `importSave` reads, even if it is broken.
    #[wasm_bindgen(js_name = packSave)]
    pub fn pack_save(save: &str) -> String {
        pack(save)
    }

    /// JSON, for the browser's storage. Players get `exportSave`.
    pub fn save(&self) -> String {
        self.0.save()
    }

    /// The save as gzip and base64, for copying.
    #[wasm_bindgen(js_name = exportSave)]
    pub fn export_save(&self) -> String {
        pack(&self.0.save())
    }

    /// Opens an exported save. Fails if there is nothing in it to go on with.
    /// Dev builds also accept JSON.
    #[wasm_bindgen(js_name = importSave)]
    pub fn import_save(text: &str) -> Result<WasmGame, JsError> {
        let opened = if cfg!(feature = "dev") && text.trim_start().starts_with('{') {
            WasmGame::open(text, None)?
        } else {
            WasmGame::open(&unpack(text)?, None)?
        };
        match &opened.1 {
            Some(rescued) if rescued.saved == Saved::Nothing => Err(JsError::new(&rescued.why)),
            _ => Ok(opened),
        }
    }

    /// Returns `{"Ok": diff}`, or `{"Err": reason}` if nothing happened.
    pub fn dispatch(&mut self, action: &str) -> Result<String, JsError> {
        let action: Action = serde_json::from_str(action)?;
        Ok(serde_json::to_string(&self.0.dispatch(action))?)
    }

    /// Returns `{"Ok": cost}` or `{"Err": reason}` without doing anything.
    pub fn check(&self, action: &str) -> Result<String, JsError> {
        let action: Action = serde_json::from_str(action)?;
        Ok(serde_json::to_string(&self.0.check(&action))?)
    }

    /// What claiming, building, upgrading or destroying costs and would change,
    /// as `before` and `after`, or `null`. Works for land that isn't owned yet, too.
    pub fn preview(&self, action: &str) -> Result<String, JsError> {
        let action: Action = serde_json::from_str(action)?;
        Ok(serde_json::to_string(&self.0.preview(&action))?)
    }

    /// For each resource of a price, whether the stores have room to save up for it.
    #[wasm_bindgen(js_name = roomFor)]
    pub fn room_for(&self, cost: &str) -> Result<String, JsError> {
        let cost = serde_json::from_str(cost)?;
        Ok(serde_json::to_string(&self.0.room_for(&cost))?)
    }

    /// The land that has its normal price only from the next level of the core on.
    #[wasm_bindgen(js_name = nextLevelReaches)]
    pub fn next_level_reaches(&self) -> Result<String, JsError> {
        Ok(serde_json::to_string(&self.0.next_level_reaches())?)
    }

    /// How long each tile takes that a scout can be sent to.
    #[wasm_bindgen(js_name = stepTimes)]
    pub fn step_times(&self, scout: u32) -> Result<String, JsError> {
        Ok(serde_json::to_string(&self.0.step_times(scout))?)
    }

    /// What sending a scout to a tile now would take and bring, or `null` if
    /// none can go there.
    pub fn trip(&self, tile: &str) -> Result<String, JsError> {
        let tile = serde_json::from_value(tile.into())?;
        Ok(serde_json::to_string(&self.0.trip(tile))?)
    }

    /// The highest level of the building on a tile that you can pay for now, or
    /// `undefined` without a building.
    #[wasm_bindgen(js_name = affordableLevel)]
    pub fn affordable_level(&self, tile: &str) -> Result<Option<u16>, JsError> {
        let tile = serde_json::from_value(tile.into())?;
        Ok(self.0.affordable_level(tile))
    }

    /// Returns a diff.
    pub fn advance(&mut self, ticks: u32) -> Result<String, JsError> {
        Ok(serde_json::to_string(&self.0.advance(ticks))?)
    }

    /// Returns a diff that contains every visible tile.
    pub fn view(&self) -> Result<String, JsError> {
        Ok(serde_json::to_string(&self.0.view())?)
    }

    /// The upgrades, what they add up to, and what fits on which terrain. Only
    /// actions change it, so there is no need to ask again after `advance`.
    pub fn shrine(&self) -> Result<String, JsError> {
        Ok(serde_json::to_string(&self.0.shrine())?)
    }

    /// What to tell a new player now.
    pub fn tutorial(&self) -> Result<String, JsError> {
        Ok(serde_json::to_string(&self.0.tutorial())?)
    }

    /// The run so far, for bug reports.
    pub fn replay(&self) -> String {
        self.0.replay().to_json()
    }

    #[wasm_bindgen(js_name = playReplay)]
    pub fn play_replay(replay: &str) -> Result<WasmGame, JsError> {
        let game = Replay::from_json(replay)?.play(embedded_data()?)?;
        Ok(WasmGame(game, None))
    }

    #[wasm_bindgen(js_name = stateHash)]
    pub fn state_hash(&self) -> String {
        self.0.state_hash()
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn embedded_data_is_valid() {
        super::embedded_data().unwrap();
    }
}
