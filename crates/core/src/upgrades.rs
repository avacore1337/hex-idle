//! The shrine: permanent upgrades and what they add up to.

use std::collections::{BTreeMap, BTreeSet};
use std::iter;

use serde::{Deserialize, Deserializer, Serialize};

use crate::data::{Buildings, Maps, Terrains};
use crate::game::Treasure;
use crate::{
    Action, Amount, DataError, DataFiles, Game, GameData, Hex, PerResource, Reason, Scouting,
};

const MOST_SCOUTS: u32 = 10;

/// Accepts `"a"` as well as `["a", "b"]`.
pub(crate) fn one_or_more<'de, D: Deserializer<'de>>(source: D) -> Result<Vec<String>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Requires {
        One(String),
        More(Vec<String>),
    }
    Ok(match Requires::deserialize(source)? {
        Requires::One(id) => vec![id],
        Requires::More(ids) => ids,
    })
}

/// `upgrades.toml`, by upgrade id.
pub type Upgrades = BTreeMap<String, Upgrade>;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Upgrade {
    pub name: String,
    /// Its place in the tree, with the shrine in the centre.
    pub at: Hex,
    /// Which part of the tree it belongs to, only for looks.
    #[serde(default)]
    pub section: String,
    /// The upgrades that it grows from. It needs all of them, and is hidden
    /// until one of them is bought.
    #[serde(default, deserialize_with = "one_or_more")]
    pub requires: Vec<String>,
    /// Shows up with this one already, although it needs `requires`.
    #[serde(default)]
    pub shown_with: Option<String>,
    /// The price of each level, in relics.
    pub costs: Vec<u32>,
    /// What each level costs in gold on top of that. Empty if none does.
    #[serde(default)]
    pub gold: Vec<Amount>,
    /// What each level adds.
    pub effect: Effect,
    /// What the levels after the first add instead, for a starting stock. Empty
    /// if they all add the same.
    #[serde(default)]
    pub later_stock: Vec<PerResource<Amount>>,
    /// The player must have spent this many relics at the shrine before.
    #[serde(default)]
    pub spend_first: u32,
    /// A good one to begin with.
    #[serde(default)]
    pub recommended: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Effect {
    /// A building that can't be built without this.
    Unlock(String),
    Terrain(ExtraTerrain),
    /// A map that can't be chosen without this.
    Map(String),
    /// The game is won. It goes on afterwards.
    Win(bool),
    /// In percent, on all income of a resource.
    Income(PerResource<u32>),
    /// In percent, on buildings that only store.
    Storage(u32),
    StartingStock(PerResource<Amount>),
    FreeClaims(u32),
    Sight(u32),
    /// How much less a building and its levels cost.
    Discount(ForBuilding),
    /// In percent, off the price of land.
    ClaimDiscount(u32),
    /// In percent, off the levels of the core.
    CoreDiscount(u32),
    /// Added to what each level of a boosting building gives.
    Boost(ForBuilding),
    /// Gives the core the room of this building, at the core's own level.
    CoreWarehouse(String),
    /// Added to the level of that room. Does nothing without it.
    CoreWarehouseLevels(u16),
    /// In percent, on all faith.
    Faith(u32),
    RelicsPerChurch(u32),
    /// Added to what a market returns, in percent of what it sells.
    Trade(u32),
    /// Takes this many percent off what one more building of the same kind adds
    /// to the price: with 20, a growth of 1.5 becomes 1.4.
    CopyGrowth(ForBuildings),
    /// The same for land.
    ClaimGrowth(u32),
    /// The same for the levels of all buildings.
    LevelGrowth(u32),
    /// The same for the faith that each relic needs.
    FaithGrowth(u32),
    Scouts(Scouting),
}

/// Lets a building stand on terrain where it normally can't.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExtraTerrain {
    pub building: String,
    pub terrain: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ForBuilding {
    pub building: String,
    pub percent: u32,
}

/// Each kind still counts by itself.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ForBuildings {
    pub buildings: Vec<String>,
    pub percent: u32,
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
    /// In percent, by building id.
    pub discount: BTreeMap<String, u32>,
    pub claim_discount: u32,
    pub core_discount: u32,
    /// In percent, by building id.
    pub boost: BTreeMap<String, u32>,
    /// The id of the building whose room the core has.
    pub core_warehouse: Option<String>,
    pub core_warehouse_levels: u16,
    pub faith: u32,
    pub relics_per_church: u32,
    pub trade: u32,
    /// In percent, by building id.
    pub copy_growth: BTreeMap<String, u32>,
    pub claim_growth: u32,
    pub level_growth: u32,
    pub faith_growth: u32,
    pub scouts: Scouting,
}

impl Upgrade {
    /// Whether this is what wins the game.
    pub(crate) fn wins(&self) -> bool {
        matches!(self.effect, Effect::Win(_))
    }

    /// Of the level after this one.
    pub fn gold_cost(&self, level: u16) -> Amount {
        let cost = self.gold.get(usize::from(level));
        cost.copied().unwrap_or(Amount::ZERO)
    }

    /// What the first `levels` levels add together.
    fn gives(&self, levels: u16) -> Effect {
        match &self.effect {
            Effect::StartingStock(first) if !self.later_stock.is_empty() => {
                let each = iter::once(first).chain(&self.later_stock);
                let none = PerResource::default();
                let all = each
                    .take(levels.into())
                    .fold(none, |sum, stock| stock.plus(&sum));
                Effect::StartingStock(all)
            }
            effect => effect.times(levels),
        }
    }

    /// Of the first `levels` levels together.
    pub(crate) fn price_of(&self, levels: u16) -> Treasure {
        let relics = self.costs.iter().take(levels.into()).copied();
        Treasure {
            relics: relics.fold(0, u32::saturating_add),
            gold: (0..levels).fold(Amount::ZERO, |sum, level| {
                sum.saturating_add(self.gold_cost(level))
            }),
        }
    }
}

/// Discounts work on what is left of the price, so they never reach 100%.
/// Rounded to whole percent.
fn off_the_rest(discount: u32, more: u32) -> u32 {
    let left = 100_u32.saturating_sub(discount) * 100_u32.saturating_sub(more);
    100 - (left + 50) / 100
}

impl Effect {
    fn times(&self, levels: u16) -> Effect {
        let times = |value: u32| value.saturating_mul(levels.into());
        let off = |percent: u32| (0..levels).fold(0, |all, _| off_the_rest(all, percent));
        match self {
            Effect::Unlock(_)
            | Effect::Terrain(_)
            | Effect::Map(_)
            | Effect::Win(_)
            | Effect::CoreWarehouse(_) => self.clone(),
            Effect::Income(percent) => Effect::Income(percent.zip(percent, |p, _| times(p))),
            Effect::Storage(percent) => Effect::Storage(times(*percent)),
            Effect::StartingStock(stock) => {
                let none = PerResource::default();
                let all = (0..levels).fold(none, |sum, _| stock.plus(&sum));
                Effect::StartingStock(all)
            }
            Effect::FreeClaims(claims) => Effect::FreeClaims(times(*claims)),
            Effect::Sight(steps) => Effect::Sight(times(*steps)),
            Effect::Discount(discount) => Effect::Discount(ForBuilding {
                building: discount.building.clone(),
                percent: off(discount.percent),
            }),
            Effect::ClaimDiscount(percent) => Effect::ClaimDiscount(off(*percent)),
            Effect::CoreDiscount(percent) => Effect::CoreDiscount(off(*percent)),
            Effect::Boost(boost) => Effect::Boost(ForBuilding {
                building: boost.building.clone(),
                percent: times(boost.percent),
            }),
            Effect::CoreWarehouseLevels(more) => {
                Effect::CoreWarehouseLevels(more.saturating_mul(levels))
            }
            Effect::Faith(percent) => Effect::Faith(times(*percent)),
            Effect::RelicsPerChurch(relics) => Effect::RelicsPerChurch(times(*relics)),
            Effect::Trade(percent) => Effect::Trade(times(*percent)),
            Effect::CopyGrowth(slower) => Effect::CopyGrowth(ForBuildings {
                buildings: slower.buildings.clone(),
                percent: times(slower.percent),
            }),
            Effect::ClaimGrowth(percent) => Effect::ClaimGrowth(times(*percent)),
            Effect::LevelGrowth(percent) => Effect::LevelGrowth(times(*percent)),
            Effect::FaithGrowth(percent) => Effect::FaithGrowth(times(*percent)),
            Effect::Scouts(scouting) => Effect::Scouts(scouting.times(levels)),
        }
    }
}

impl Bonuses {
    /// Ignores upgrades that don't exist.
    pub(crate) fn new(upgrades: &Upgrades, levels: &BTreeMap<String, u16>) -> Bonuses {
        let mut total = Bonuses::default();
        for (id, &level) in levels {
            if let Some(upgrade) = upgrades.get(id) {
                total.add(&upgrade.gives(level));
            }
        }
        total
    }

    fn add(&mut self, effect: &Effect) {
        let add = |total: &mut u32, more: &u32| *total = total.saturating_add(*more);
        let discount = |total: &mut u32, more: &u32| *total = off_the_rest(*total, *more);
        match effect {
            Effect::Unlock(building) => {
                self.unlocked.insert(building.clone());
            }
            Effect::Terrain(extra) => {
                self.terrain.insert(extra.clone());
            }
            // The shrine lists the maps themselves, and says that you have won.
            Effect::Map(_) | Effect::Win(_) => {}
            Effect::Income(percent) => {
                self.income = self.income.zip(percent, u32::saturating_add);
            }
            Effect::Storage(percent) => add(&mut self.storage, percent),
            Effect::StartingStock(stock) => self.starting_stock = self.starting_stock.plus(stock),
            Effect::FreeClaims(claims) => add(&mut self.free_claims, claims),
            Effect::Sight(steps) => add(&mut self.sight, steps),
            Effect::Discount(cheaper) => {
                let building = cheaper.building.clone();
                discount(self.discount.entry(building).or_default(), &cheaper.percent);
            }
            Effect::ClaimDiscount(percent) => discount(&mut self.claim_discount, percent),
            Effect::CoreDiscount(percent) => discount(&mut self.core_discount, percent),
            Effect::Boost(boost) => {
                let building = boost.building.clone();
                add(self.boost.entry(building).or_default(), &boost.percent);
            }
            Effect::CoreWarehouse(building) => self.core_warehouse = Some(building.clone()),
            Effect::CoreWarehouseLevels(more) => {
                let levels = &mut self.core_warehouse_levels;
                *levels = levels.saturating_add(*more);
            }
            Effect::Faith(percent) => add(&mut self.faith, percent),
            Effect::RelicsPerChurch(relics) => add(&mut self.relics_per_church, relics),
            Effect::Trade(percent) => add(&mut self.trade, percent),
            Effect::CopyGrowth(slower) => {
                for building in &slower.buildings {
                    let total = self.copy_growth.entry(building.clone()).or_default();
                    add(total, &slower.percent);
                }
            }
            Effect::ClaimGrowth(percent) => add(&mut self.claim_growth, percent),
            Effect::LevelGrowth(percent) => add(&mut self.level_growth, percent),
            Effect::FaithGrowth(percent) => add(&mut self.faith_growth, percent),
            Effect::Scouts(scouting) => self.scouts.add(scouting),
        }
    }
}

/// What the shrine shows, and what the terrain accepts. Only an action can
/// change it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Shrine {
    /// By upgrade id. Those that aren't within reach yet are left out.
    pub upgrades: BTreeMap<String, UpgradeView>,
    /// Where all of them are, for drawing the shrine. Never changes.
    pub layout: BTreeMap<String, UpgradePlace>,
    pub bonuses: Bonuses,
    /// The map of this run, or another one if it no longer exists.
    pub next_map: String,
    /// The names of all maps that can be chosen now, by id.
    pub maps: BTreeMap<String, String>,
    /// By terrain id. Buildings that can never stand there are left out.
    pub fits: BTreeMap<String, Vec<Fit>>,
    pub won: Option<Victory>,
    /// What taking back all upgrades returns. `None` if that isn't possible now.
    pub gives_back: Option<Treasure>,
}

/// The first time that the game was won.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Victory {
    pub runs: u32,
    /// All runs together.
    pub ticks: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct UpgradePlace {
    pub at: Hex,
    pub section: String,
    pub requires: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct UpgradeView {
    pub name: String,
    pub at: Hex,
    pub section: String,
    pub requires: Vec<String>,
    /// The names of those that the next level still needs.
    pub needs: Vec<String>,
    /// Where the upgrades are that grow from it, also those that are hidden.
    pub leads_to: Vec<Hex>,
    /// What the first level adds.
    pub effect: Effect,
    /// What the levels you have add up to. `None` without any.
    pub now: Option<Effect>,
    /// The same with one level more. `None` at the highest level.
    pub next: Option<Effect>,
    pub level: u16,
    pub max_level: usize,
    /// In relics. `None` at the highest level.
    pub cost: Option<u32>,
    /// Needed on top of `cost`.
    pub gold: Amount,
    /// Whether there are enough relics for the next level.
    pub affordable: bool,
    /// What must be spent on others first. `None` once it has been.
    pub spend_first: Option<Spending>,
    /// A good one to begin with, until you have it.
    pub recommended: bool,
    /// Why it can't be bought now.
    pub problem: Option<Reason>,
}

/// In relics.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Spending {
    pub spent: u32,
    pub needed: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Fit {
    pub building: String,
    /// The upgrade that must be bought first.
    pub needs: Option<String>,
    /// The page doesn't mention gold before the player has got that far.
    pub makes_gold: bool,
}

impl Game {
    pub fn shrine(&self) -> Shrine {
        let view = |id: &String, upgrade: &Upgrade| {
            let missing = |id: &&String| self.upgrade_level(id) == 0;
            let needs: Vec<&String> = upgrade.requires.iter().filter(missing).collect();
            let hidden = !needs.is_empty() && needs.len() == upgrade.requires.len();
            let shown = upgrade.shown_with.iter().any(|id| !missing(&id));
            // What won the game stays after taking back the others.
            if hidden && !shown && self.upgrade_level(id) == 0 {
                return None;
            }
            let level = self.upgrade_level(id);
            let cost = upgrade.costs.get(usize::from(level)).copied();
            let gold = upgrade.gold_cost(level);
            let wallet = &self.state().meta;
            let action = Action::BuyUpgrade {
                upgrade: id.clone(),
            };
            Some(UpgradeView {
                name: upgrade.name.clone(),
                at: upgrade.at,
                section: upgrade.section.clone(),
                requires: upgrade.requires.clone(),
                needs: needs
                    .into_iter()
                    .filter(|_| cost.is_some())
                    .map(|id| self.data().upgrades[id].name.clone())
                    .collect(),
                leads_to: self
                    .data()
                    .upgrades
                    .values()
                    .filter(|other| other.requires.contains(id))
                    .map(|other| other.at)
                    .collect(),
                effect: upgrade.effect.clone(),
                now: (level > 0).then(|| upgrade.gives(level)),
                next: cost.map(|_| upgrade.gives(level.saturating_add(1))),
                level,
                max_level: upgrade.costs.len(),
                cost,
                gold,
                affordable: cost.is_some_and(|cost| cost <= wallet.relics) && gold <= wallet.gold,
                spend_first: cost.and_then(|_| self.left_to_spend(upgrade)),
                recommended: upgrade.recommended && level == 0,
                problem: self.check(&action).err(),
            })
        };
        let upgrades = self.data().upgrades.iter();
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
                    let makes = self.data().buildings[building].produces_per_second.as_ref();
                    Some(Fit {
                        building: building.clone(),
                        needs,
                        makes_gold: makes.is_some_and(|income| income.gold > Amount::ZERO),
                    })
                })
                .collect()
        };
        let maps = &self.data().maps;
        let is_open = |id: &str| self.check_map(id).is_ok();
        let same = Some(self.map_id()).filter(|id| is_open(id));
        let next = same.or_else(|| maps.keys().map(String::as_str).find(|id| is_open(id)));
        let terrain = self.data().terrain.keys();
        Shrine {
            upgrades: upgrades
                .filter_map(|(id, upgrade)| Some((id.clone(), view(id, upgrade)?)))
                .collect(),
            layout: self
                .data()
                .upgrades
                .iter()
                .map(|(id, upgrade)| {
                    let place = UpgradePlace {
                        at: upgrade.at,
                        section: upgrade.section.clone(),
                        requires: upgrade.requires.clone(),
                    };
                    (id.clone(), place)
                })
                .collect(),
            bonuses: self.bonuses().clone(),
            maps: maps
                .iter()
                .filter(|(id, _)| is_open(id))
                .filter_map(|(id, map)| Some((id.clone(), map.name.clone()?)))
                .collect(),
            next_map: next
                .expect("the data has a map that is open from the start")
                .to_owned(),
            fits: terrain.map(|id| (id.clone(), fits(id))).collect(),
            won: self.state().meta.won,
            gives_back: self
                .check(&Action::ResetUpgrades)
                .is_ok()
                .then(|| self.paid_for_upgrades()),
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

/// How many relics can be spent without anything that needs `spend_first`.
fn most_to_spend(upgrades: &Upgrades) -> u32 {
    let mut open: BTreeSet<&String> = BTreeSet::new();
    loop {
        let before = open.len();
        for (id, upgrade) in upgrades {
            let reached = upgrade.requires.iter().all(|id| open.contains(id));
            if upgrade.spend_first == 0 && reached {
                open.insert(id);
            }
        }
        if open.len() == before {
            break;
        }
    }
    let costs = open.iter().flat_map(|id| &upgrades[*id].costs);
    costs.fold(0, |sum, cost| sum.saturating_add(*cost))
}

pub(crate) fn validate(
    upgrades: &Upgrades,
    buildings: &Buildings,
    terrain: &Terrains,
    maps: &Maps,
) -> Result<(), DataError> {
    let mut total = Bonuses::default();
    let mut taken = BTreeSet::new();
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
        if !upgrade.gold.is_empty() && upgrade.gold.len() != upgrade.costs.len() {
            return err("gold", "needs a price for each level, like `costs`".into());
        }
        if let Some(with) = &upgrade.shown_with
            && !upgrades.contains_key(with)
        {
            return err("shown_with", format!("there is no upgrade `{with}`"));
        }
        let mut before: Vec<&String> = upgrade.requires.iter().collect();
        let mut next = 0;
        while let Some(&required) = before.get(next) {
            let Some(found) = upgrades.get(required) else {
                return err("requires", format!("there is no upgrade `{required}`"));
            };
            for id in &found.requires {
                if !before.contains(&id) {
                    before.push(id);
                }
            }
            next += 1;
        }
        if before.contains(&id) {
            return err("requires", "goes round in a circle".into());
        }
        // The central one is the shrine itself, and grows from nothing.
        let is_central = upgrade.requires.is_empty() && upgrade.at == Hex::CENTRE;
        let mut parents: Vec<Hex> = upgrade.requires.iter().map(|id| upgrades[id].at).collect();
        if parents.is_empty() {
            parents.push(Hex::CENTRE);
        }
        let is_near = |parent: &Hex| (1..=5).contains(&parent.distance(upgrade.at));
        if !is_central && !parents.iter().all(is_near) {
            return err("at", "isn't within 5 steps of what it grows from".into());
        }
        if !taken.insert(upgrade.at) {
            return err("at", "is already taken".into());
        }
        let later = upgrade.later_stock.len();
        let has_stock = matches!(upgrade.effect, Effect::StartingStock(_));
        if later > 0 && (!has_stock || later + 1 != upgrade.costs.len()) {
            let problem = "needs a starting stock, and one entry for each level after the first";
            return err("later_stock", problem.into());
        }
        let known = |building: &String| buildings.contains_key(building);
        let once = upgrade.costs.len() == 1;
        let problem = match &upgrade.effect {
            Effect::Unlock(building) if !known(building) => "names an unknown building",
            Effect::Terrain(extra) if !known(&extra.building) => "names an unknown building",
            Effect::Terrain(extra) if !terrain.contains_key(&extra.terrain) => {
                "names an unknown terrain"
            }
            Effect::Map(map) if !maps.contains_key(map) => "names an unknown map",
            Effect::CoreWarehouse(building)
                if buildings.get(building).is_none_or(|b| b.capacity.is_none()) =>
            {
                "names a building without room"
            }
            Effect::Unlock(_)
            | Effect::Terrain(_)
            | Effect::Map(_)
            | Effect::Win(_)
            | Effect::CoreWarehouse(_)
                if !once =>
            {
                "can only have one level"
            }
            Effect::Discount(discount) if !known(&discount.building) => "names an unknown building",
            Effect::CopyGrowth(slower)
                if slower.buildings.is_empty() || !slower.buildings.iter().all(known) =>
            {
                "names no building, or an unknown one"
            }
            Effect::Boost(boost)
                if buildings
                    .get(&boost.building)
                    .is_none_or(|b| b.boosts.is_none()) =>
            {
                "names a building that doesn't boost others"
            }
            _ => {
                total.add(&upgrade.gives(u16::try_from(upgrade.costs.len()).unwrap_or(u16::MAX)));
                let discounts = [&total.claim_discount, &total.core_discount];
                if total.discount.values().chain(discounts).any(|&p| p >= 100) {
                    "makes something free"
                } else if total.scouts.crew > MOST_SCOUTS {
                    "adds up to too many scouts"
                } else if total
                    .copy_growth
                    .values()
                    .chain([
                        &total.claim_growth,
                        &total.level_growth,
                        &total.faith_growth,
                    ])
                    .any(|&percent| percent >= 100)
                {
                    "stops a price from growing"
                } else {
                    continue;
                }
            }
        };
        return err("effect", problem.into());
    }

    let most = most_to_spend(upgrades);
    if let Some((id, _)) = upgrades.iter().find(|(_, u)| u.spend_first > most) {
        let field = format!("{id}.spend_first");
        let problem = "is more than all others cost";
        return Err(DataError::new(DataFiles::UPGRADES, field, problem));
    }

    let needs_chart = |id: &String| {
        let mut effects = upgrades.values().map(|upgrade| &upgrade.effect);
        effects.any(|effect| matches!(effect, Effect::Map(map) if map == id))
    };
    if maps.keys().all(needs_chart) {
        let problem = "leaves no map that is open from the start";
        return Err(DataError::new(DataFiles::UPGRADES, "map", problem));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::game::tests::test_data;
    use crate::{Action, Amount, Effect, Game, PerResource, Reason};

    #[test]
    fn later_levels_can_give_a_larger_stock() {
        let mut data = test_data();
        let timber = |amount| PerResource {
            timber: Amount::parse(amount).unwrap(),
            ..PerResource::default()
        };
        let own = data.economy.starting_stock.timber;
        let upgrade = data.upgrades.get_mut("supplies").unwrap();
        upgrade.effect = Effect::StartingStock(timber("40"));
        upgrade.later_stock = vec![timber("50"), timber("70")];
        let mut game = Game::new(data, "first", 1).unwrap();
        game.state_mut().meta.relics = 100;
        game.dispatch(Action::SetSail).unwrap();

        for (now, next) in [("40", Some("90")), ("90", Some("160")), ("160", None)] {
            let upgrade = "supplies".to_owned();
            game.dispatch(Action::BuyUpgrade { upgrade }).unwrap();
            let view = &game.shrine().upgrades["supplies"];
            let stock = |amount| Effect::StartingStock(timber(amount));
            assert_eq!(view.now, Some(stock(now)));
            assert_eq!(view.next, next.map(stock));
        }
        let map = "first".to_owned();
        game.dispatch(Action::StartRun { map }).unwrap();
        let more = Amount::parse("160").unwrap();
        assert_eq!(game.stock().timber, own.saturating_add(more));
    }

    fn buy(game: &mut Game, upgrade: &str) -> Result<(), Reason> {
        let upgrade = upgrade.to_owned();
        game.dispatch(Action::BuyUpgrade { upgrade }).map(drop)
    }

    /// At the shrine with 100 relics and 100 gold. `chart` wins the game for 7
    /// relics and 5 gold, once 2 were spent on others.
    fn with_chart() -> Game {
        let mut data = test_data();
        let hundred = Amount::parse("100").unwrap();
        data.upgrades.get_mut("smelter").unwrap().gold = vec![Amount::parse("3").unwrap()];
        let mut chart = data.upgrades["more_stone"].clone();
        chart.effect = Effect::Win(true);
        chart.requires = vec!["more_stone".to_owned()];
        chart.costs = vec![7];
        chart.gold = vec![Amount::parse("5").unwrap()];
        chart.spend_first = 2;
        data.upgrades.insert("chart".to_owned(), chart);
        let mut game = Game::new(data, "first", 1).unwrap();
        let state = game.state_mut();
        // Also what the run started with, so that a replay has them too.
        for meta in [&mut state.meta, &mut state.run.start] {
            meta.relics = 100;
            meta.gold = hundred;
        }
        game.dispatch(Action::SetSail).unwrap();
        game
    }

    #[test]
    fn taking_back_all_upgrades_returns_what_they_really_cost() {
        let mut game = with_chart();
        let before = game.clone();
        let refused = Err(Reason::NoUpgrades);
        assert_eq!(game.dispatch(Action::ResetUpgrades), refused);
        assert_eq!(game.shrine().gives_back, None);
        buy(&mut game, "smelter").unwrap();
        buy(&mut game, "more_stone").unwrap();
        let paid = game.state().meta.spent;
        assert_eq!(paid.gold, Amount::parse("3").unwrap());

        // Prices that change later don't matter.
        let mut data = game.data().clone();
        for upgrade in data.upgrades.values_mut() {
            upgrade.costs.iter_mut().for_each(|cost| *cost *= 3);
        }
        let mut game = Game::load(data, &game.save()).unwrap();
        assert_eq!(game.shrine().gives_back, Some(paid));
        game.dispatch(Action::ResetUpgrades).unwrap();
        assert_eq!(game.state().meta, before.state().meta);
        assert_eq!(game.bonuses(), before.bonuses());
        assert_eq!(game.shrine().gives_back, None);

        // What was given back doesn't count towards goals any more.
        let needed = 2;
        buy(&mut game, "more_stone").unwrap();
        game.dispatch(Action::ResetUpgrades).unwrap();
        game.state_mut()
            .meta
            .upgrades
            .insert("more_stone".to_owned(), 1);
        assert_eq!(buy(&mut game, "chart"), Err(Reason::TooFewSpent { needed }));
    }

    #[test]
    fn what_won_the_game_stays_after_taking_back_the_rest() {
        let mut game = with_chart();
        for upgrade in ["smelter", "more_stone", "more_stone", "chart"] {
            buy(&mut game, upgrade).unwrap();
        }
        let won = game.state().meta.won;
        assert!(won.is_some());
        // Also if the price of winning changes later.
        for costs in [1, 9, 50] {
            let mut data = game.data().clone();
            data.upgrades.get_mut("chart").unwrap().costs = vec![costs];
            let mut game = Game::load(data, &game.save()).unwrap();
            assert_eq!(
                game.shrine().gives_back.unwrap().relics,
                100 - 7 - game.state().meta.relics
            );
            game.dispatch(Action::ResetUpgrades).unwrap();
            assert_eq!(game.state().meta.relics, 93);
        }
        game.dispatch(Action::ResetUpgrades).unwrap();
        let meta = &game.state().meta;
        assert_eq!((meta.won, meta.upgrades.len()), (won, 1));
        assert_eq!((meta.spent.relics, meta.relics), (7, 93));
        assert_eq!(meta.gold, Amount::parse("95").unwrap());
        // Complete, so it needs nothing any more.
        let chart = &game.shrine().upgrades["chart"];
        assert_eq!(
            (chart.level, chart.cost, chart.spend_first),
            (1, None, None)
        );
        assert!(chart.needs.is_empty());
        assert_eq!(game.shrine().gives_back, None);
        let refused = Err(Reason::NoUpgrades);
        assert_eq!(game.dispatch(Action::ResetUpgrades), refused);

        let loaded = Game::load(game.data().clone(), &game.save()).unwrap();
        assert_eq!(loaded.state(), game.state());
        let replay = game.replay();
        let played = replay.play(game.data().clone()).unwrap();
        assert_eq!(played.state(), game.state());
    }

    #[test]
    fn upgrades_can_only_be_taken_back_between_runs() {
        let mut game = with_chart();
        buy(&mut game, "smelter").unwrap();
        let map = "first".to_owned();
        game.dispatch(Action::StartRun { map }).unwrap();
        assert_eq!(game.shrine().gives_back, None);
        let refused = Err(Reason::RunNotEnded);
        assert_eq!(game.dispatch(Action::ResetUpgrades), refused);
    }

    #[test]
    fn gold_comes_home_and_buys_upgrades() {
        let mut data = test_data();
        let gold = |text| Amount::parse(text).unwrap();
        let upgrade = data.upgrades.get_mut("lumber_mill").unwrap();
        upgrade.gold = vec![gold("50")];
        let mut game = Game::new(data, "first", 1).unwrap();
        let state = game.state_mut();
        state.meta.relics = 100;
        state.run.stock.gold = gold("49");
        game.dispatch(Action::SetSail).unwrap();
        assert_eq!(game.view().relics.gold, gold("49"));

        let buy = Action::BuyUpgrade {
            upgrade: "lumber_mill".to_owned(),
        };
        let missing = gold("1");
        let refused = Err(Reason::NotEnoughGold { missing });
        assert_eq!(game.dispatch(buy.clone()), refused);
        let view = &game.shrine().upgrades["lumber_mill"];
        assert_eq!((view.gold, view.affordable), (gold("50"), false));

        game.state_mut().meta.gold = gold("51");
        game.dispatch(buy).unwrap();
        assert_eq!(game.view().relics.gold, gold("1"));
        // It is kept, but not as something to build with.
        let map = "first".to_owned();
        game.dispatch(Action::StartRun { map }).unwrap();
        assert_eq!(game.view().relics.gold, gold("1"));
        assert_eq!(game.stock().gold, PerResource::<Amount>::default().gold);
    }
}
