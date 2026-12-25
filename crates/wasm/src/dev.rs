//! Extra calls for the dev UI. Cheats themselves go through `dispatch`.

use std::collections::BTreeMap;

use hex_core::{Action, Amount, Building, PerResource, Preset};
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

/// What the dev UI can choose from.
#[derive(Serialize)]
struct Choices {
    /// Seed by map id.
    maps: BTreeMap<String, u32>,
    /// Those along a game in order, and then those for testing.
    presets: Vec<PresetChoice>,
    /// Name by building id.
    buildings: BTreeMap<String, String>,
    /// By building id, for those that raise the income of their neighbours.
    boosts: BTreeMap<String, BoostChoice>,
    /// By building id, for those that trade.
    trades: BTreeMap<String, TradeChoice>,
    /// By building id, what the first level makes per second.
    makes: BTreeMap<String, PerResource<Amount>>,
    /// By building id, where it can stand without other upgrades.
    stands_on: BTreeMap<String, Vec<String>>,
    /// The castle level that a building needs.
    core_levels: BTreeMap<String, u16>,
    /// By building id, what a level adds to all income for each type of
    /// building next to it, in percent.
    town_halls: BTreeMap<String, u16>,
    /// By building id.
    watchtowers: BTreeMap<String, TowerChoice>,
    /// The ids of all bridges.
    bridges: Vec<String>,
    /// Name by terrain id.
    terrain: BTreeMap<String, String>,
    /// The ids of terrain that isn't land.
    blocked: Vec<String>,
    /// By upgrade id, also those that the shrine still hides.
    upgrades: BTreeMap<String, UpgradeChoice>,
    /// Id and title of the tutorial's steps, in order.
    tutorial: Vec<(String, String)>,
}

#[derive(Serialize)]
struct BoostChoice {
    buildings: Vec<String>,
    /// For each level.
    percent: u16,
}

#[derive(Serialize)]
struct TradeChoice {
    /// For each level.
    percent: u16,
    returns: u16,
}

#[derive(Serialize)]
struct TowerChoice {
    near: u32,
    farther: u32,
}

#[derive(Serialize)]
struct UpgradeChoice {
    name: String,
    max_level: usize,
}

/// Of the buildings that have it.
fn each<T>(
    buildings: &BTreeMap<String, Building>,
    what: impl Fn(&Building) -> Option<T>,
) -> BTreeMap<String, T> {
    let found = buildings.iter();
    found
        .filter_map(|(id, building)| Some((id.clone(), what(building)?)))
        .collect()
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
        let buildings = data.buildings.clone();
        let choices = Choices {
            makes: each(&buildings, |b| b.produces_per_second.clone()),
            stands_on: each(&buildings, |b| Some(b.terrain.clone())),
            core_levels: each(&buildings, |b| (b.core_level > 0).then_some(b.core_level)),
            town_halls: each(&buildings, |b| Some(b.town_hall.as_ref()?.percent)),
            bridges: each(&buildings, |b| b.bridge.then_some(()))
                .into_keys()
                .collect(),
            watchtowers: each(&buildings, |b| {
                let tower = b.watchtower.as_ref()?;
                let (near, farther) = (tower.near, tower.farther);
                Some(TowerChoice { near, farther })
            }),
            tutorial: steps.map(|step| (step.id, step.title)).collect(),
            upgrades: data
                .upgrades
                .into_iter()
                .map(|(id, u)| {
                    let max_level = u.costs.len();
                    let name = u.name;
                    (id, UpgradeChoice { name, max_level })
                })
                .collect(),
            maps: data.maps.into_iter().map(|(id, m)| (id, m.seed)).collect(),
            presets,
            boosts: data
                .buildings
                .iter()
                .filter_map(|(id, b)| {
                    let boost = b.boosts.as_ref()?;
                    let buildings = boost.buildings.clone();
                    let percent = boost.percent;
                    Some((id.clone(), BoostChoice { buildings, percent }))
                })
                .collect(),
            trades: data
                .buildings
                .iter()
                .filter_map(|(id, b)| {
                    let trades = b.trades.as_ref()?;
                    let (percent, returns) = (trades.percent, trades.returns);
                    Some((id.clone(), TradeChoice { percent, returns }))
                })
                .collect(),
            buildings: data
                .buildings
                .into_iter()
                .map(|(id, b)| (id, b.name))
                .collect(),
            blocked: data
                .terrain
                .iter()
                .filter(|(_, t)| t.blocked)
                .map(|(id, _)| id.clone())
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
