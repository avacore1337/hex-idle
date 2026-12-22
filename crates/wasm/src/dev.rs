//! Extra calls for the dev UI. Cheats themselves go through `dispatch`.

use std::collections::BTreeMap;

use hex_core::{Action, Preset};
use serde::Serialize;
use wasm_bindgen::prelude::*;

use crate::{WasmGame, embedded_data};

const PRESETS: &str = include_str!("../../../data/dev/presets.toml");

/// What the dev UI can choose from.
#[derive(Serialize)]
struct Choices {
    /// Seed by map id.
    maps: BTreeMap<String, u32>,
    /// Description by preset name.
    presets: BTreeMap<String, String>,
    /// Name by building id.
    buildings: BTreeMap<String, String>,
    /// Name by terrain id.
    terrain: BTreeMap<String, String>,
    /// Ids of the buildings that each terrain accepts.
    fits: BTreeMap<String, Vec<String>>,
}

#[wasm_bindgen(js_class = Game)]
impl WasmGame {
    #[wasm_bindgen(js_name = devChoices)]
    pub fn dev_choices() -> Result<String, JsError> {
        let data = embedded_data()?;
        let presets = Preset::parse_all(PRESETS)?.into_iter();
        let fitting = |terrain: &String| {
            let buildings = data.buildings.iter();
            let fits = buildings.filter(|(_, b)| b.terrain.contains(terrain));
            fits.map(|(id, _)| id.clone()).collect()
        };
        let choices = Choices {
            fits: data
                .terrain
                .keys()
                .map(|t| (t.clone(), fitting(t)))
                .collect(),
            maps: data.maps.into_iter().map(|(id, m)| (id, m.seed)).collect(),
            presets: presets.map(|(id, p)| (id, p.description)).collect(),
            buildings: data
                .buildings
                .into_iter()
                .map(|(id, b)| (id, b.name))
                .collect(),
            terrain: data
                .terrain
                .into_iter()
                .map(|(id, t)| (id, t.name))
                .collect(),
        };
        Ok(serde_json::to_string(&choices)?)
    }

    #[wasm_bindgen(js_name = devPreset)]
    pub fn dev_preset(name: &str) -> Result<WasmGame, JsError> {
        let mut presets = Preset::parse_all(PRESETS)?;
        let preset = presets
            .remove(name)
            .ok_or_else(|| JsError::new(&format!("there is no preset called `{name}`")))?;
        let game = preset.start(embedded_data()?);
        Ok(WasmGame(game.map_err(|e| JsError::new(&e))?))
    }

    /// The current situation, in the format of `presets.toml`.
    #[wasm_bindgen(js_name = devExportPreset)]
    pub fn dev_export_preset(&self, name: &str) -> String {
        self.0.to_preset(name)
    }

    #[wasm_bindgen(js_name = devInspect)]
    pub fn dev_inspect(&self) -> Result<String, JsError> {
        Ok(serde_json::to_string(&self.0.inspect())?)
    }

    /// Returns `{"Ok": view}` at the moment `action` becomes possible, or
    /// `{"Err": reason}` if that takes too long, and then no time has passed.
    #[wasm_bindgen(js_name = devAdvanceUntil)]
    pub fn dev_advance_until(&mut self, action: &str, max_ticks: u32) -> Result<String, JsError> {
        let action: Action = serde_json::from_str(action)?;
        Ok(serde_json::to_string(
            &self.0.advance_until(&action, max_ticks),
        )?)
    }
}
