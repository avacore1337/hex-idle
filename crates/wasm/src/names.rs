//! Names and facts about buildings, terrain and upgrades that never change
//! during a game.

use std::collections::BTreeMap;

use hex_core::{Amount, Building, PerResource, terrain_income};
use serde::Serialize;
use wasm_bindgen::prelude::*;

use crate::{WasmGame, embedded_data};

#[derive(Serialize)]
struct Names {
    /// Name by building id.
    buildings: BTreeMap<String, String>,
    /// By building id, for those that raise the income of their neighbours.
    boosts: BTreeMap<String, BoostNames>,
    /// By building id, for those that trade.
    trades: BTreeMap<String, TradeNames>,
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
    watchtowers: BTreeMap<String, TowerNames>,
    /// The ids of all bridges.
    bridges: Vec<String>,
    /// Name by terrain id.
    terrain: BTreeMap<String, String>,
    /// How much more a building makes there, in percent, by terrain id.
    terrain_income: BTreeMap<String, PerResource<u32>>,
    /// How much better a building on claimed ruins is, in percent.
    ruins_bonus: u32,
    /// The ids of terrain that isn't land.
    blocked: Vec<String>,
    /// By upgrade id, also those that the shrine still hides.
    upgrades: BTreeMap<String, UpgradeNames>,
}

#[derive(Serialize)]
struct BoostNames {
    buildings: Vec<String>,
    /// For each level.
    percent: u16,
}

#[derive(Serialize)]
struct TradeNames {
    /// For each level.
    percent: u16,
    returns: u16,
}

#[derive(Serialize)]
struct TowerNames {
    near: u32,
    farther: u32,
}

#[derive(Serialize)]
struct UpgradeNames {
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
    /// JSON. Needs no game.
    pub fn names() -> Result<String, JsError> {
        let data = embedded_data()?;
        let buildings = &data.buildings;
        let names = Names {
            makes: each(buildings, |b| b.produces_per_second.clone()),
            stands_on: each(buildings, |b| Some(b.terrain.clone())),
            core_levels: each(buildings, |b| (b.core_level > 0).then_some(b.core_level)),
            town_halls: each(buildings, |b| Some(b.town_hall.as_ref()?.percent)),
            bridges: each(buildings, |b| b.bridge.then_some(()))
                .into_keys()
                .collect(),
            watchtowers: each(buildings, |b| {
                let tower = b.watchtower.as_ref()?;
                let (near, farther) = (tower.near, tower.farther);
                Some(TowerNames { near, farther })
            }),
            boosts: each(buildings, |b| {
                let boost = b.boosts.as_ref()?;
                let (buildings, percent) = (boost.buildings.clone(), boost.percent);
                Some(BoostNames { buildings, percent })
            }),
            trades: each(buildings, |b| {
                let trades = b.trades.as_ref()?;
                let (percent, returns) = (trades.percent, trades.returns);
                Some(TradeNames { percent, returns })
            }),
            buildings: each(buildings, |b| Some(b.name.clone())),
            upgrades: data
                .upgrades
                .into_iter()
                .map(|(id, u)| {
                    let max_level = u.costs.len();
                    let name = u.name;
                    (id, UpgradeNames { name, max_level })
                })
                .collect(),
            blocked: data
                .terrain
                .iter()
                .filter(|(_, t)| t.blocked)
                .map(|(id, _)| id.clone())
                .collect(),
            terrain_income: terrain_income(&data.terrain),
            ruins_bonus: data.economy.ruins_bonus,
            terrain: data
                .terrain
                .into_iter()
                .map(|(id, t)| (id, t.name))
                .collect(),
        };
        Ok(serde_json::to_string(&names)?)
    }
}
