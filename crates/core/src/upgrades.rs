//! The shrine: permanent upgrades and what they add up to.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::data::{Buildings, Terrains};
use crate::{Action, Amount, DataError, DataFiles, Game, GameData, PerResource, Reason};

/// `upgrades.toml`, by upgrade id.
pub type Upgrades = BTreeMap<String, Upgrade>;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Upgrade {
    pub name: String,
    pub branch: Branch,
    /// The upgrade that must be bought first.
    pub requires: Option<String>,
    /// The price of each level, in relics.
    pub costs: Vec<u32>,
    /// What each level adds.
    pub effect: Effect,
}

/// In the order that the shrine shows them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Branch {
    Wood,
    Stone,
    Metal,
    Warehouses,
    Settling,
    Faith,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Effect {
    /// A building that can't be built without this.
    Unlock(String),
    Terrain(ExtraTerrain),
    /// In percent, on all income of a resource.
    Income(PerResource<u32>),
    /// In percent, on buildings that only store.
    Storage(u32),
    StartingStock(PerResource<Amount>),
    FreeClaims(u32),
    Sight(u32),
    /// In percent, off everything that churches cost.
    ChurchDiscount(u32),
    RelicsPerChurch(u32),
}

/// Lets a building stand on terrain where it normally can't.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExtraTerrain {
    pub building: String,
    pub terrain: String,
}

/// Everything that the bought upgrades give together.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Bonuses {
    pub unlocked: BTreeSet<String>,
    pub terrain: BTreeSet<ExtraTerrain>,
    pub income: PerResource<u32>,
    pub storage: u32,
    pub starting_stock: PerResource<Amount>,
    pub free_claims: u32,
    pub sight: u32,
    pub church_discount: u32,
    pub relics_per_church: u32,
}

impl Bonuses {
    /// Ignores upgrades that don't exist.
    pub(crate) fn new(upgrades: &Upgrades, levels: &BTreeMap<String, u16>) -> Bonuses {
        let mut total = Bonuses::default();
        for (id, &level) in levels {
            if let Some(upgrade) = upgrades.get(id) {
                for _ in 0..level {
                    total.add(&upgrade.effect);
                }
            }
        }
        total
    }

    fn add(&mut self, effect: &Effect) {
        let add = |total: &mut u32, more: &u32| *total = total.saturating_add(*more);
        match effect {
            Effect::Unlock(building) => {
                self.unlocked.insert(building.clone());
            }
            Effect::Terrain(extra) => {
                self.terrain.insert(extra.clone());
            }
            Effect::Income(percent) => {
                self.income = self.income.zip(percent, u32::saturating_add);
            }
            Effect::Storage(percent) => add(&mut self.storage, percent),
            Effect::StartingStock(stock) => self.starting_stock = self.starting_stock.plus(stock),
            Effect::FreeClaims(claims) => add(&mut self.free_claims, claims),
            Effect::Sight(steps) => add(&mut self.sight, steps),
            Effect::ChurchDiscount(percent) => add(&mut self.church_discount, percent),
            Effect::RelicsPerChurch(relics) => add(&mut self.relics_per_church, relics),
        }
    }
}

/// What the shrine shows, and what the terrain accepts. Only an action can
/// change it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Shrine {
    /// Each upgrade comes after the one it requires.
    pub branches: BTreeMap<Branch, Vec<UpgradeView>>,
    pub bonuses: Bonuses,
    /// The map of this run, or another one if it no longer exists.
    pub next_map: String,
    /// By terrain id. Buildings that can never stand there are left out.
    pub fits: BTreeMap<String, Vec<Fit>>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct UpgradeView {
    pub id: String,
    pub name: String,
    pub effect: Effect,
    pub level: u16,
    pub max_level: usize,
    /// In relics. `None` at the highest level.
    pub cost: Option<u32>,
    /// Why it can't be bought now.
    pub problem: Option<Reason>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Fit {
    pub building: String,
    /// The upgrade that must be bought first.
    pub needs: Option<String>,
}

impl Game {
    pub fn shrine(&self) -> Shrine {
        let upgrades = &self.data().upgrades;
        let mut branches: BTreeMap<Branch, Vec<UpgradeView>> = BTreeMap::new();
        let mut ordered: Vec<_> = upgrades.iter().collect();
        ordered.sort_by_key(|(id, _)| steps_from_root(upgrades, id));
        for (id, upgrade) in ordered {
            let action = Action::BuyUpgrade {
                upgrade: id.clone(),
            };
            let level = self.upgrade_level(id);
            branches
                .entry(upgrade.branch)
                .or_default()
                .push(UpgradeView {
                    id: id.clone(),
                    name: upgrade.name.clone(),
                    effect: upgrade.effect.clone(),
                    level,
                    max_level: upgrade.costs.len(),
                    cost: upgrade.costs.get(usize::from(level)).copied(),
                    problem: self.check(&action).err(),
                });
        }
        let fits = |terrain: &str| {
            let buildings = self.data().buildings.keys();
            let fit = |building: &String| match self.fits(terrain, building) {
                Ok(()) => Some(None),
                Err(Reason::Locked { upgrade }) => Some(Some(upgrade)),
                Err(_) => None,
            };
            buildings
                .filter_map(|building| {
                    let needs = fit(building)?;
                    let building = building.clone();
                    Some(Fit { building, needs })
                })
                .collect()
        };
        let maps = &self.data().maps;
        let same = maps.get_key_value(self.map_id());
        let next = same.or_else(|| maps.first_key_value());
        let terrain = self.data().terrain.keys();
        Shrine {
            branches,
            bonuses: self.bonuses().clone(),
            next_map: next.expect("the data has at least one map").0.clone(),
            fits: terrain.map(|id| (id.clone(), fits(id))).collect(),
        }
    }

    /// Whether a building can stand on a kind of terrain.
    pub(crate) fn fits(&self, terrain: &str, building: &str) -> Result<(), Reason> {
        let GameData {
            buildings,
            upgrades,
            ..
        } = self.data();
        let accepts = &buildings
            .get(building)
            .ok_or(Reason::UnknownBuilding)?
            .terrain;
        let unlock = upgrades
            .iter()
            .find(|(_, u)| matches!(&u.effect, Effect::Unlock(id) if id == building));
        let extra = upgrades.iter().find(|(_, u)| {
            matches!(&u.effect, Effect::Terrain(e) if e.building == building && e.terrain == terrain)
        });
        let needed = if accepts.iter().any(|t| t == terrain) {
            [unlock, None]
        } else if extra.is_some() {
            [unlock, extra]
        } else {
            return Err(Reason::WrongTerrain);
        };
        let mut needed = needed.into_iter().flatten().map(|(id, _)| id);
        match needed.find(|id| self.upgrade_level(id) == 0) {
            Some(id) => Err(Reason::Locked {
                upgrade: id.clone(),
            }),
            None => Ok(()),
        }
    }
}

/// `requires` never loops, because the data has been validated.
fn steps_from_root(upgrades: &Upgrades, id: &str) -> usize {
    let mut steps = 0;
    let mut next = upgrades[id].requires.as_ref();
    while let Some(id) = next {
        steps += 1;
        next = upgrades[id].requires.as_ref();
    }
    steps
}

pub(crate) fn validate(
    upgrades: &Upgrades,
    buildings: &Buildings,
    terrain: &Terrains,
) -> Result<(), DataError> {
    let mut discount: u32 = 0;
    for (id, upgrade) in upgrades {
        let err = |field: &str, problem: String| {
            let field = format!("{id}.{field}");
            Err(DataError::new(DataFiles::UPGRADES, field, problem))
        };
        if upgrade.costs.is_empty() || upgrade.costs.contains(&0) {
            return err("costs", "needs a price above 0 for each level".into());
        }
        if u16::try_from(upgrade.costs.len()).is_err() {
            return err("costs", "has too many levels".into());
        }
        let mut next = upgrade.requires.as_ref();
        for _ in 0..=upgrades.len() {
            let Some(required) = next else { break };
            match upgrades.get(required) {
                None => return err("requires", format!("there is no upgrade `{required}`")),
                Some(found) => next = found.requires.as_ref(),
            }
        }
        if next.is_some() {
            return err("requires", "goes round in a circle".into());
        }
        let known = |building: &String| buildings.contains_key(building);
        let once = upgrade.costs.len() == 1;
        let problem = match &upgrade.effect {
            Effect::Unlock(building) if !known(building) => "names an unknown building",
            Effect::Terrain(extra) if !known(&extra.building) => "names an unknown building",
            Effect::Terrain(extra) if !terrain.contains_key(&extra.terrain) => {
                "names an unknown terrain"
            }
            Effect::Unlock(_) | Effect::Terrain(_) if !once => "can only have one level",
            Effect::ChurchDiscount(percent) => {
                let levels = u32::try_from(upgrade.costs.len()).unwrap_or(u32::MAX);
                discount = discount.saturating_add(percent.saturating_mul(levels));
                if discount < 100 {
                    continue;
                }
                "makes churches free"
            }
            _ => continue,
        };
        return err("effect", problem.into());
    }
    Ok(())
}
