//! Extra calls for the dev menu. Cheats themselves go through `dispatch`.

use std::collections::BTreeMap;

use hex_core::{Action, Preset};
use serde::Serialize;
use wasm_bindgen::prelude::*;

use crate::{WasmGame, embedded_data};

const PRESETS: &str = include_str!("../../../data/dev/presets.toml");

#[derive(Serialize)]
struct PresetChoice {
    id: String,
    description: String,
    /// Its place in the progress of a game, or nothing if it is for testing.
    stage: Option<u16>,
}

/// What the dev menu can choose from.
#[derive(Serialize)]
struct Choices {
    /// Seed by map id.
    maps: BTreeMap<String, u32>,
    /// Those along a game in order, and then those for testing.
    presets: Vec<PresetChoice>,
    /// Id and title of the tutorial's steps, in order.
    tutorial: Vec<(String, String)>,
}

#[wasm_bindgen(js_class = Game)]
impl WasmGame {
    #[wasm_bindgen(js_name = devChoices)]
    pub fn dev_choices() -> Result<String, JsError> {
        let data = embedded_data()?;
        let mut presets: Vec<PresetChoice> = Preset::parse_all(PRESETS)?
            .into_iter()
            .map(|(id, preset)| PresetChoice {
                id,
                description: preset.description,
                stage: preset.stage,
            })
            .collect();
        presets.sort_by_key(|preset| preset.stage.unwrap_or(u16::MAX));
        let steps = data.tutorial.steps.into_iter();
        let choices = Choices {
            tutorial: steps.map(|step| (step.id, step.title)).collect(),
            maps: data.maps.into_iter().map(|(id, m)| (id, m.seed)).collect(),
            presets,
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
        Ok(WasmGame(game.map_err(|e| JsError::new(&e))?, None))
    }

    /// As if the shrine had changed so much that everybody gets a refund.
    #[wasm_bindgen(js_name = devRefund)]
    pub fn dev_refund(&self) -> WasmGame {
        self.0.refund().into()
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
