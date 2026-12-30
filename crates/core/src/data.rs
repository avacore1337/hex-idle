//! Game data: parsing and validation. Callers supply the file contents.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::island::{behind, deal};
use crate::map::{Map, positions, river_course};
use crate::upgrades::{self, Upgrades, one_or_more};
use crate::{Amount, Hex, TICKS_PER_SECOND};

/// The text of every data file.
#[derive(Clone, Copy, Debug)]
pub struct DataFiles<'a> {
    pub economy: &'a str,
    pub terrain: &'a str,
    pub buildings: &'a str,
    pub maps: &'a str,
    pub upgrades: &'a str,
    pub costs: &'a str,
    pub tables: &'a str,
}

impl DataFiles<'_> {
    pub const ECONOMY: &'static str = "economy.toml";
    pub const BUILDINGS: &'static str = "buildings.toml";
    pub const TERRAIN: &'static str = "terrain.toml";
    pub const MAPS: &'static str = "maps.toml";
    pub const UPGRADES: &'static str = "upgrades.toml";
    pub const COSTS: &'static str = "costs.toml";
    pub const TABLES: &'static str = "tables.toml";
}

/// Says which file and field is wrong, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DataError {
    pub file: String,
    /// Dotted path, or empty if the whole file is unreadable.
    pub field: String,
    pub problem: String,
}

impl DataError {
    pub fn new(file: &str, field: impl Into<String>, problem: impl Into<String>) -> Self {
        DataError {
            file: file.to_owned(),
            field: field.into(),
            problem: problem.into(),
        }
    }
}

impl fmt::Display for DataError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: ", self.file)?;
        if !self.field.is_empty() {
            write!(f, "{}: ", self.field)?;
        }
        f.write_str(&self.problem)
    }
}

impl std::error::Error for DataError {}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PerResource<T> {
    pub timber: T,
    pub stone: T,
    pub metal: T,
    pub food: T,
    /// Not on the first map. What is left at the end of a run is kept.
    pub gold: T,
}

impl PerResource<Amount> {
    /// What is needed on top of `self` to pay `cost`, or `None` if it is enough.
    pub fn missing(&self, cost: &PerResource<Amount>) -> Option<PerResource<Amount>> {
        let missing = cost.minus(self);
        (missing != PerResource::default()).then_some(missing)
    }

    /// Never goes below zero.
    pub fn minus(&self, other: &PerResource<Amount>) -> PerResource<Amount> {
        self.zip(other, Amount::saturating_sub)
    }

    /// Never goes above [`Amount::MAX`].
    pub fn plus(&self, other: &PerResource<Amount>) -> PerResource<Amount> {
        self.zip(other, Amount::saturating_add)
    }

    pub fn map(&self, f: impl Fn(Amount) -> Amount) -> PerResource<Amount> {
        self.zip(self, |amount, _| f(amount))
    }
}

impl<T: Copy> PerResource<T> {
    /// Combines each resource with the same one in `other`.
    pub fn zip<U: Copy, V>(&self, other: &PerResource<U>, f: impl Fn(T, U) -> V) -> PerResource<V> {
        PerResource {
            timber: f(self.timber, other.timber),
            stone: f(self.stone, other.stone),
            metal: f(self.metal, other.metal),
            food: f(self.food, other.food),
            gold: f(self.gold, other.gold),
        }
    }
}

impl<T> PerResource<T> {
    /// Each with its name, always in the same order.
    pub fn each(&self) -> [(&'static str, &T); 5] {
        [
            ("timber", &self.timber),
            ("stone", &self.stone),
            ("metal", &self.metal),
            ("food", &self.food),
            ("gold", &self.gold),
        ]
    }

    pub fn each_mut(&mut self) -> [(&'static str, &mut T); 5] {
        [
            ("timber", &mut self.timber),
            ("stone", &mut self.stone),
            ("metal", &mut self.metal),
            ("food", &mut self.food),
            ("gold", &mut self.gold),
        ]
    }
}

impl PerResource<Vec<i64>> {
    /// Like `entry`, but past the end everything costs as much as the last one.
    /// Only the dev UI gets there, by owning water.
    pub(crate) fn entry_or_last(&self, index: usize) -> Option<PerResource<Amount>> {
        self.entry(index.min(self.timber.len().checked_sub(1)?))
    }

    /// Row `index` of a cost table, or `None` past its end.
    pub fn entry(&self, index: usize) -> Option<PerResource<Amount>> {
        let entry = |table: &[i64]| Amount::from_micros(*table.get(index)?);
        Some(PerResource {
            timber: entry(&self.timber)?,
            stone: entry(&self.stone)?,
            metal: entry(&self.metal)?,
            food: entry(&self.food)?,
            gold: entry(&self.gold)?,
        })
    }
}

/// `economy.toml`
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Economy {
    pub starting_stock: PerResource<Amount>,
    pub core_income_per_second: PerResource<Amount>,
    pub base_cap: Amount,
    /// How many tiles away the player can see from owned land.
    pub sight: u32,
    /// The first one is what every run starts with.
    pub core_levels: Vec<CoreLevel>,
    #[serde(default)]
    pub sail: SailMinimum,
    /// Each level of a building after the first makes this many times as much
    /// as the first one.
    #[serde(default = "same")]
    pub later_levels: u16,
    /// Each level makes this many times as much as the one before, instead of
    /// what `later_levels` adds.
    #[serde(default)]
    pub income_growth: Option<Amount>,
    /// Raising this gives everybody their relics and gold back to spend again.
    #[serde(default)]
    pub refunds: u32,
    /// Each step beyond the reach of the core makes land this many times more
    /// expensive. Without it, nothing out there can be claimed.
    #[serde(default)]
    pub distance_growth: Option<Amount>,
    /// Free claims are only for land this near to the core, and have to be used
    /// before anything farther away. Without it, they are for any land.
    #[serde(default)]
    pub free_claims_within: Option<u32>,
    /// How much better a building on claimed ruins is, in percent.
    #[serde(default)]
    pub ruins_bonus: u32,
    #[serde(default)]
    pub scouts: crate::ScoutRules,
}

fn same() -> u16 {
    1
}

/// How many relics a run must be worth before it can end.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SailMinimum {
    pub first: u32,
    /// Added every time.
    pub more: u32,
    pub most: u32,
}

impl SailMinimum {
    pub(crate) fn after(&self, sailed: u32) -> u32 {
        let needed = self.first.saturating_add(self.more.saturating_mul(sailed));
        needed.min(self.most)
    }
}

/// What the core does at one level. Replaces what the level before did.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CoreLevel {
    /// Of going to this level from the one before.
    #[serde(default)]
    pub cost: PerResource<Amount>,
    /// How many tiles away from the core land can be claimed.
    pub claim_distance: u32,
    /// Added to all income, in percent.
    #[serde(default)]
    pub income: u32,
    /// What setting sail gives for it.
    #[serde(default)]
    pub relics: u32,
    /// How good a warehouse the core is, once an upgrade makes it one. Without
    /// it, the same as the core's level.
    #[serde(default)]
    pub warehouse_level: Option<u16>,
}

/// `terrain.toml`, by terrain id.
pub type Terrains = BTreeMap<String, Terrain>;

/// How much more buildings make, in percent, for the terrain where they do.
pub fn terrain_income(terrain: &Terrains) -> BTreeMap<String, PerResource<u32>> {
    let better = terrain
        .iter()
        .filter(|(_, terrain)| terrain.income != PerResource::default());
    better
        .map(|(id, terrain)| (id.clone(), terrain.income.clone()))
        .collect()
}

/// The sides of a water tile that have land behind them. Side 0 is in the east,
/// and they go on clockwise. `None` for land.
pub fn shore(terrain: &Terrains, map: &Map, tile: Hex) -> Option<Vec<usize>> {
    let is_water = |tile: &Hex| map.get(tile).map(|id| terrain[id].water);
    if is_water(&tile) != Some(true) {
        return None;
    }
    // They go counterclockwise.
    let next = tile.neighbours();
    let has_land = |side: &usize| is_water(&next[(6 - side) % 6]) == Some(false);
    Some((0..6).filter(has_land).collect())
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Terrain {
    pub name: String,
    /// Can be seen but not claimed.
    #[serde(default)]
    pub blocked: bool,
    /// Scouts cross it only with an upgrade, also if it isn't blocked.
    #[serde(default)]
    pub scouts_swim: bool,
    /// With an upgrade, scouts cross it, although it is blocked.
    #[serde(default)]
    pub scouts_climb: bool,
    /// How much more a building here makes, in percent.
    #[serde(default)]
    pub income: PerResource<u32>,
    /// It is drawn with a shore where it meets land.
    #[serde(default)]
    pub water: bool,
    /// What can be claimed here once you own the land.
    pub ruins: Option<Ruins>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ruins {
    /// The terrain that is left afterwards.
    pub becomes: String,
    /// The first entry is for ruins next to the core, the second for ruins two
    /// tiles away, and so on. The last one is also for all that are farther.
    pub by_distance: Vec<RuinsPrize>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuinsPrize {
    /// What setting sail gives for having claimed them.
    pub relics: u32,
    pub cost: PerResource<Amount>,
    /// Relics that scouts can carry home, on top of that.
    #[serde(default)]
    pub loose: u32,
}

impl Ruins {
    pub(crate) fn prize(&self, distance: u32) -> &RuinsPrize {
        let index = usize::try_from(distance).unwrap_or(usize::MAX);
        let last = self.by_distance.len() - 1;
        &self.by_distance[index.saturating_sub(1).min(last)]
    }
}

/// `maps.toml`, by map id.
pub type Maps = BTreeMap<String, MapSpec>;

/// What a map is generated from.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MapSpec {
    /// Players can only choose maps with a name.
    #[serde(default)]
    pub name: Option<String>,
    /// Includes the core.
    pub tiles: u16,
    pub seed: u32,
    pub core_terrain: String,
    /// Fixed terrain around the core, ring by ring, from the east going
    /// counterclockwise.
    #[serde(default)]
    pub rings: Vec<Vec<String>>,
    /// Terrain at exact places, instead of what the rest gives.
    #[serde(default)]
    pub fixed: BTreeMap<Hex, String>,
    /// Land next to the core that every run starts with.
    #[serde(default)]
    pub start: BTreeSet<Hex>,
    /// Runs from coast to coast, instead of what the mix gives.
    #[serde(default)]
    pub river: Option<River>,
    /// Makes every run after the first one have another layout: the seeds of the
    /// second, the third and so on, over and over.
    #[serde(default)]
    pub later_seeds: Vec<u32>,
    /// Cut the island into parts, always in the same place. Then the mix is
    /// dealt out ring by ring in each part.
    #[serde(default)]
    pub walls: Vec<Wall>,
    /// Terrain at a fixed distance, but anywhere on that ring.
    #[serde(default)]
    pub places: Vec<Place>,
    #[serde(default)]
    pub banks: Option<Banks>,
    /// Terrain all around the island, on top of `tiles`.
    #[serde(default)]
    pub sea: Option<String>,
    /// Relative share of each terrain id among the remaining tiles.
    pub mix: BTreeMap<String, u16>,
}

impl MapSpec {
    /// The seed for a run after setting sail this often.
    pub fn seed_after(&self, sailed: u32) -> u32 {
        let Some(later) = sailed.checked_sub(1).filter(|_| self.is_dealt_anew()) else {
            return self.seed;
        };
        self.later_seeds[later as usize % self.later_seeds.len()]
    }

    /// Whether every run has another layout.
    pub fn is_dealt_anew(&self) -> bool {
        !self.later_seeds.is_empty()
    }

    /// Whether a run on this map can have this seed. A map that stays the same
    /// takes any, for testing.
    pub(crate) fn uses(&self, seed: u32) -> bool {
        !self.is_dealt_anew() || seed == self.seed || self.later_seeds.contains(&seed)
    }
}

/// A river or a mountain range, from coast to coast.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wall {
    pub terrain: String,
    pub course: BTreeSet<Hex>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Place {
    pub terrain: String,
    /// Steps from the core.
    pub distance: u32,
    /// Behind the wall of this terrain, or else on the side of the core.
    #[serde(default)]
    pub beyond: Option<String>,
    /// So near that wall that you can see it from the side of the core.
    #[serde(default)]
    pub in_sight: bool,
}

/// Replaces some land along a wall, on the side of the core.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Banks {
    pub along: String,
    pub terrain: String,
    pub tiles: u16,
}

/// The seed decides its course.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct River {
    pub terrain: String,
    /// How many tiles from the core it is at its nearest.
    pub distance: u32,
    /// It cuts off the side that this tile is on.
    pub beyond: Hex,
    /// Terrain of some tiles along the near bank, and how many of them.
    pub shallows: String,
    pub shallow_banks: u16,
}

/// `buildings.toml`, by building id.
pub type Buildings = BTreeMap<String, Building>;

/// A building either boosts, or makes faith, or trades, or produces, stores or
/// both.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Building {
    pub name: String,
    /// Ids of the terrain it can stand on.
    pub terrain: Vec<String>,
    /// Cost of the first one, at level 1.
    pub cost: PerResource<Amount>,
    /// Income added by each level.
    pub produces_per_second: Option<PerResource<Amount>>,
    /// Cap added by level 1. Each further level adds more; see `Costs`.
    pub capacity: Option<PerResource<Amount>>,
    pub boosts: Option<Boost>,
    pub trades: Option<Trades>,
    /// Makes it a church, which also gives relics for its levels.
    pub faith_per_second: Option<Amount>,
    /// Stands on blocked terrain next to your land. Setting sail needs one,
    /// and there can only be one. It has no levels.
    #[serde(default)]
    pub harbour: bool,
    /// Stands on blocked terrain next to your land, and lets you claim the land
    /// next to it. There can only be one, and it has no levels.
    #[serde(default)]
    pub bridge: bool,
    /// Raises all income. There can only be one.
    pub town_hall: Option<TownHall>,
    /// Lets you claim land that is too far for the core. It has no levels.
    pub watchtower: Option<Watchtower>,
    /// The core needs this level in the same run before it can be built.
    #[serde(default)]
    pub core_level: u16,
    /// Instead of the growth of `copies` and `upgrade` in `Costs`.
    pub growth: Option<CostGrowth>,
    /// Added to the upgrade costs from some level on.
    pub later_upgrades: Option<LaterUpgrades>,
}

impl Building {
    pub(crate) fn is_unique(&self) -> bool {
        self.harbour || self.town_hall.is_some()
    }

    pub(crate) fn has_levels(&self) -> bool {
        !self.on_water() && self.watchtower.is_none()
    }

    /// Whether `ruins_bonus` does anything for it.
    pub(crate) fn gains_on_ruins(&self) -> bool {
        self.capacity.is_some()
            || self.produces_per_second.is_some()
            || self.faith_per_second.is_some()
            || self.boosts.is_some()
    }

    /// Makes its terrain worth claiming, although that is blocked.
    pub(crate) fn on_water(&self) -> bool {
        self.harbour || self.bridge
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TownHall {
    /// Each level adds this much to all income, for each different type of
    /// building next to it.
    pub percent: u16,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Watchtower {
    /// How many tiles around it it helps.
    pub near: u32,
    /// How many tiles farther than the core allows. More towers don't add up.
    pub farther: u32,
}

/// How the costs of one type of building grow.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CostGrowth {
    pub copies: Amount,
    pub upgrade: Amount,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LaterUpgrades {
    /// The first level that costs extra.
    pub from_level: u16,
    /// Grows like other upgrade costs.
    pub cost: PerResource<Amount>,
}

/// Sells some of what is above its cap for what is below it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Trades {
    /// How much each level sells, in percent of the income of that resource.
    /// All of them together never sell more than the income.
    pub percent: u16,
    /// What you get for it, in percent of what was sold.
    pub returns: u16,
}

/// Raises the income of neighbouring buildings of some types.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Boost {
    #[serde(rename = "building", deserialize_with = "one_or_more")]
    pub buildings: Vec<String>,
    /// Added by each level.
    pub percent: u16,
}

/// `costs.toml`: how costs and capacity grow. `cargo xtask tables` turns it into
/// `tables.toml`, which has the prices that the simulation uses.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Costs {
    pub max_level: u16,
    pub claim: Claim,
    pub copies: Growth,
    pub upgrade: Levels,
    pub capacity: Levels,
    pub faith: Faith,
}

/// How much faith the relics of one run need.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Faith {
    pub max_relics: u16,
    pub first_relic: Amount,
    pub growth: Amount,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Claim {
    pub max_claims: u16,
    /// Cost of the first claim.
    pub cost: PerResource<Amount>,
    pub growth: Amount,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Growth {
    pub growth: Amount,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Levels {
    pub growth: Amount,
    /// Makes all levels after the first this many times more expensive, or
    /// larger.
    #[serde(default = "one")]
    pub first: Amount,
}

fn one() -> Amount {
    Amount::from_micros(Amount::UNIT).unwrap_or(Amount::MAX)
}

/// `tables.toml`, in millionths of a unit.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tables {
    /// Entry `n` is the cost of the next claim after `n` claims.
    pub claim: PerResource<Vec<i64>>,
    /// Entry `n` is the faith that one more relic needs after `n` relics.
    pub faith: Vec<i64>,
    pub buildings: BTreeMap<String, BuildingTable>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BuildingTable {
    /// Entry `n` is the cost of building one when you already have `n`.
    pub build: PerResource<Vec<i64>>,
    /// Entry `n` is the cost of going from level `n` to level `n + 1`.
    /// Entry 0 is only the base cost; use `build` for new buildings.
    pub upgrade: PerResource<Vec<i64>>,
    /// Entry `n` is the cap that going from level `n` to `n + 1` adds.
    pub capacity: Option<PerResource<Vec<i64>>>,
}

/// The hand-written files, validated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceData {
    pub economy: Economy,
    pub terrain: Terrains,
    pub buildings: Buildings,
    pub maps: Maps,
    pub upgrades: Upgrades,
    pub costs: Costs,
}

/// All game data, validated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameData {
    pub economy: Economy,
    pub terrain: Terrains,
    pub buildings: Buildings,
    pub maps: Maps,
    pub upgrades: Upgrades,
    /// Only for upgrades that make prices grow more slowly. The prices without
    /// them are in `tables`.
    pub costs: Costs,
    pub tables: Tables,
    /// Empty unless added.
    pub tutorial: crate::Tutorial,
}

impl SourceData {
    /// Ignores `files.tables`, which is generated from the result.
    pub fn parse(files: DataFiles) -> Result<SourceData, DataError> {
        let data = SourceData {
            economy: from_toml(DataFiles::ECONOMY, files.economy)?,
            terrain: from_toml(DataFiles::TERRAIN, files.terrain)?,
            buildings: from_toml(DataFiles::BUILDINGS, files.buildings)?,
            maps: from_toml(DataFiles::MAPS, files.maps)?,
            upgrades: from_toml(DataFiles::UPGRADES, files.upgrades)?,
            costs: from_toml(DataFiles::COSTS, files.costs)?,
        };
        data.economy.validate()?;
        validate_terrain(&data.terrain)?;
        validate_buildings(&data.buildings, &data.terrain)?;
        upgrades::validate(&data.upgrades, &data.buildings, &data.terrain, &data.maps)?;
        let levels = data.economy.core_levels.len();
        for (id, building) in &data.buildings {
            if usize::from(building.core_level) > levels {
                let field = format!("{id}.core_level");
                let problem = "is above the highest level";
                return Err(DataError::new(DataFiles::BUILDINGS, field, problem));
            }
        }
        data.costs.validate()?;
        validate_maps(&data)?;
        Ok(data)
    }
}

impl GameData {
    pub fn parse(files: DataFiles) -> Result<GameData, DataError> {
        let source = SourceData::parse(files)?;
        let tables: Tables = from_toml(DataFiles::TABLES, files.tables)?;
        tables.validate(&source)?;
        Ok(GameData {
            economy: source.economy,
            terrain: source.terrain,
            buildings: source.buildings,
            upgrades: source.upgrades,
            costs: source.costs,
            maps: source.maps,
            tables,
            tutorial: crate::Tutorial::default(),
        })
    }
}

pub(crate) fn from_toml<T: DeserializeOwned>(file: &str, text: &str) -> Result<T, DataError> {
    let parser = toml::Deserializer::parse(text)
        .map_err(|e| DataError::new(file, "", e.to_string().trim_end()))?;
    serde_path_to_error::deserialize(parser).map_err(|e| {
        let path = e.path().to_string();
        let field = if path == "." { String::new() } else { path };
        DataError::new(file, field, e.inner().message())
    })
}

impl Economy {
    /// What a building makes at this level, if it makes `rate` at the first.
    pub fn made_at(&self, rate: Amount, level: u16) -> Amount {
        let steps = level.saturating_sub(1);
        if let Some(growth) = self.income_growth {
            return rate.grown(growth, steps);
        }
        let times = i64::from(steps) * i64::from(self.later_levels) + 1;
        Amount::from_micros(rate.micros().saturating_mul(times)).unwrap_or(Amount::MAX)
    }

    fn validate(&self) -> Result<(), DataError> {
        let err = |field: &str, problem: &str| DataError::new(DataFiles::ECONOMY, field, problem);
        check_rate(
            DataFiles::ECONOMY,
            "core_income_per_second",
            &self.core_income_per_second,
        )?;
        if self.base_cap.micros() < Amount::UNIT {
            return Err(err("base_cap", "must be at least 1"));
        }
        if self.sight == 0 {
            // Then nothing could ever be claimed.
            return Err(err("sight", "must be at least 1"));
        }
        if self.later_levels == 0 {
            return Err(err("later_levels", "must be at least 1"));
        }
        if self
            .income_growth
            .is_some_and(|growth| growth.micros() < Amount::UNIT)
        {
            return Err(err("income_growth", "must be at least 1"));
        }
        if self
            .distance_growth
            .is_some_and(|growth| growth.micros() < Amount::UNIT)
        {
            return Err(err("distance_growth", "must be at least 1"));
        }
        if self.free_claims_within == Some(0) {
            return Err(err("free_claims_within", "must be at least 1"));
        }
        if self.sail.most < self.sail.first {
            return Err(err("sail.most", "must be at least `first`"));
        }
        let Some(first) = self.core_levels.first() else {
            return Err(err("core_levels", "must have at least one level"));
        };
        if first.cost != PerResource::default() {
            let problem = "must be left out, because every run starts with this level";
            return Err(err("core_levels[0].cost", problem));
        }
        if first.claim_distance == 0 {
            return Err(err("core_levels[0].claim_distance", "must be at least 1"));
        }
        if u16::try_from(self.core_levels.len()).is_err() {
            return Err(err("core_levels", "has too many levels"));
        }
        for (index, pair) in self.core_levels.windows(2).enumerate() {
            let (before, level) = (&pair[0], &pair[1]);
            let field = |name: &str| format!("core_levels[{}].{name}", index + 1);
            check_cost(DataFiles::ECONOMY, &field("cost"), &level.cost)?;
            for (name, before, now) in [
                (
                    "claim_distance",
                    before.claim_distance,
                    level.claim_distance,
                ),
                ("income", before.income, level.income),
                ("relics", before.relics, level.relics),
                (
                    "warehouse_level",
                    before.warehouse_level.unwrap_or(0).into(),
                    level.warehouse_level.unwrap_or(u16::MAX).into(),
                ),
            ] {
                if now < before {
                    let problem = "must not be less than at the level before";
                    return Err(err(&field(name), problem));
                }
            }
        }
        Ok(())
    }
}

fn validate_terrain(terrain: &Terrains) -> Result<(), DataError> {
    let file = DataFiles::TERRAIN;
    for (id, kind) in terrain {
        if let Some(ruins) = &kind.ruins {
            if ruins.by_distance.is_empty() {
                let field = format!("{id}.ruins.by_distance");
                return Err(DataError::new(file, field, "must not be empty"));
            }
            for (index, prize) in ruins.by_distance.iter().enumerate() {
                let field = format!("{id}.ruins.by_distance[{index}].cost");
                check_cost(file, &field, &prize.cost)?;
            }
            let becomes = terrain.get(&ruins.becomes);
            if becomes.is_none_or(|t| t.blocked || t.ruins.is_some()) {
                let problem = format!("`{}` isn't ordinary land", ruins.becomes);
                return Err(DataError::new(file, format!("{id}.ruins.becomes"), problem));
            }
        }
    }
    Ok(())
}

fn validate_buildings(buildings: &Buildings, terrain: &Terrains) -> Result<(), DataError> {
    let file = DataFiles::BUILDINGS;
    if buildings.is_empty() {
        return Err(DataError::new(file, "", "has no buildings"));
    }
    for (id, building) in buildings {
        let field = |name: &str| format!("{id}.{name}");
        check_cost(file, &field("cost"), &building.cost)?;
        if building.terrain.is_empty() {
            return Err(DataError::new(file, field("terrain"), "must not be empty"));
        }
        for wanted in &building.terrain {
            check_terrain(file, &field("terrain"), wanted, terrain)?;
            if building.on_water() && !terrain[wanted].blocked {
                let problem = format!("`{wanted}` isn't blocked, and this needs water");
                return Err(DataError::new(file, field("terrain"), problem));
            }
        }
        if let Some(growth) = &building.growth {
            for (name, growth) in [("copies", growth.copies), ("upgrade", growth.upgrade)] {
                if growth.micros() < Amount::UNIT {
                    let field = field(&format!("growth.{name}"));
                    return Err(DataError::new(file, field, "must be at least 1"));
                }
            }
        }
        if let Some(later) = &building.later_upgrades {
            check_cost(file, &field("later_upgrades.cost"), &later.cost)?;
            if later.from_level < 2 {
                let field = field("later_upgrades.from_level");
                return Err(DataError::new(file, field, "must be at least 2"));
            }
        }
        let kinds = [
            building.produces_per_second.is_some() || building.capacity.is_some(),
            building.boosts.is_some(),
            building.faith_per_second.is_some(),
            building.trades.is_some(),
            building.harbour,
            building.bridge,
            building.town_hall.is_some(),
            building.watchtower.is_some(),
        ];
        if kinds.into_iter().filter(|&is| is).count() != 1 {
            let problem = "needs either `boosts`, or `faith_per_second`, or `trades`, or \
                           `harbour`, or `bridge`, or `town_hall`, or `watchtower`, or \
                           `produces_per_second`, `capacity` or both";
            return Err(DataError::new(file, id, problem));
        }
        if building
            .town_hall
            .as_ref()
            .is_some_and(|hall| hall.percent == 0)
        {
            let problem = "must be above 0";
            return Err(DataError::new(file, field("town_hall.percent"), problem));
        }
        if let Some(tower) = &building.watchtower
            && (tower.near == 0 || tower.farther == 0)
        {
            let problem = "must reach something";
            return Err(DataError::new(file, field("watchtower"), problem));
        }
        if let Some(faith) = building.faith_per_second {
            check_per_tick(file, &field("faith_per_second"), faith)?;
        }
        if let Some(rate) = &building.produces_per_second {
            check_rate(file, &field("produces_per_second"), rate)?;
            if *rate == PerResource::default() {
                let problem = "must produce something";
                return Err(DataError::new(file, field("produces_per_second"), problem));
            }
        }
        if building.capacity == Some(PerResource::default()) {
            let problem = "must store something";
            return Err(DataError::new(file, field("capacity"), problem));
        }
        if let Some(trades) = &building.trades
            && (trades.percent == 0 || trades.returns == 0 || trades.returns >= 100)
        {
            let problem = "must sell something, and return less than it sells";
            return Err(DataError::new(file, field("trades"), problem));
        }
        if let Some(boost) = &building.boosts {
            for target in &boost.buildings {
                let found = buildings.get(target);
                if found.is_none_or(|b| b.produces_per_second.is_none()) {
                    let problem = format!("`{target}` doesn't produce anything");
                    return Err(DataError::new(file, field("boosts.building"), problem));
                }
            }
            if boost.percent == 0 {
                let problem = "must be above 0";
                return Err(DataError::new(file, field("boosts.percent"), problem));
            }
        }
    }
    Ok(())
}

impl Costs {
    fn validate(&self) -> Result<(), DataError> {
        let file = DataFiles::COSTS;
        for (field, count) in [
            ("max_level", self.max_level),
            ("claim.max_claims", self.claim.max_claims),
            ("faith.max_relics", self.faith.max_relics),
        ] {
            if count == 0 {
                return Err(DataError::new(file, field, "must be above 0"));
            }
        }
        check_cost(file, "claim.cost", &self.claim.cost)?;
        if self.faith.first_relic == Amount::ZERO {
            return Err(DataError::new(file, "faith.first_relic", "must be above 0"));
        }
        for (field, growth) in [
            ("claim.growth", self.claim.growth),
            ("copies.growth", self.copies.growth),
            ("upgrade.growth", self.upgrade.growth),
            ("upgrade.first", self.upgrade.first),
            ("capacity.growth", self.capacity.growth),
            ("faith.growth", self.faith.growth),
        ] {
            if growth.micros() < Amount::UNIT {
                return Err(DataError::new(file, field, "must be at least 1"));
            }
        }
        Ok(())
    }
}

impl Tables {
    /// Catches tables that were edited by hand or clearly belong to other
    /// data. `cargo xtask tables --check` is what proves they are up to date.
    fn validate(&self, source: &SourceData) -> Result<(), DataError> {
        let file = DataFiles::TABLES;
        let claim = &source.costs.claim;
        check_cost_table("claim", &self.claim, &claim.cost, claim.max_claims)?;
        let faith = &source.costs.faith;
        check_table("faith", &self.faith, faith.first_relic, faith.max_relics)?;
        for id in self.buildings.keys() {
            if !source.buildings.contains_key(id) {
                let problem = "is not in buildings.toml";
                return Err(DataError::new(file, format!("buildings.{id}"), problem));
            }
        }
        for (id, building) in &source.buildings {
            let field = format!("buildings.{id}");
            let Some(table) = self.buildings.get(id) else {
                let problem = "is missing; run `cargo xtask tables`";
                return Err(DataError::new(file, field, problem));
            };
            let levels = source.costs.max_level;
            let copies = source.costs.claim.max_claims;
            let build = format!("{field}.build");
            check_cost_table(&build, &table.build, &building.cost, copies)?;
            let upgrade = format!("{field}.upgrade");
            check_cost_table(&upgrade, &table.upgrade, &building.cost, levels)?;
            let field = format!("{field}.capacity");
            match (&table.capacity, &building.capacity) {
                (Some(table), Some(first)) => check_cost_table(&field, table, first, levels)?,
                (None, None) => {}
                _ => {
                    let problem = "doesn't match buildings.toml; run `cargo xtask tables`";
                    return Err(DataError::new(file, field, problem));
                }
            }
        }
        Ok(())
    }
}

fn validate_maps(data: &SourceData) -> Result<(), DataError> {
    let file = DataFiles::MAPS;
    if data.maps.is_empty() {
        return Err(DataError::new(file, "", "has no maps"));
    }
    for (id, map) in &data.maps {
        let field = |name: &str| format!("{id}.{name}");
        if map.tiles < 2 {
            return Err(DataError::new(file, field("tiles"), "must be at least 2"));
        }
        // The core is free, but the view always shows the price of one more
        // building, so the tables need a row to spare on a full map.
        if map.tiles > data.costs.claim.max_claims {
            let problem = "must be at most claim.max_claims in costs.toml";
            return Err(DataError::new(file, field("tiles"), problem));
        }
        check_terrain(
            file,
            &field("core_terrain"),
            &map.core_terrain,
            &data.terrain,
        )?;
        let mut fixed = 0;
        for (index, ring) in map.rings.iter().enumerate() {
            let field = field(&format!("rings[{index}]"));
            let expected = 6 * (index + 1);
            if ring.len() != expected {
                let problem = format!("has {} tiles, expected {expected}", ring.len());
                return Err(DataError::new(file, field, problem));
            }
            for wanted in ring {
                check_terrain(file, &field, wanted, &data.terrain)?;
            }
            fixed += expected;
        }
        if fixed >= usize::from(map.tiles) {
            return Err(DataError::new(
                file,
                field("rings"),
                "has more than `tiles`",
            ));
        }
        let places = positions(map.tiles.into());
        let farthest = places.last().map_or(0, |t| t.distance(Hex::CENTRE));
        let reach = data.economy.core_levels.last();
        if data.economy.distance_growth.is_none()
            && reach.is_none_or(|level| level.claim_distance < farthest)
        {
            let problem = format!(
                "reaches {farthest} tiles away, farther than claim_distance in economy.toml"
            );
            return Err(DataError::new(file, field("tiles"), problem));
        }
        for (tile, wanted) in &map.fixed {
            check_terrain(file, &field("fixed"), wanted, &data.terrain)?;
            if *tile == Hex::CENTRE || !places.contains(tile) {
                let problem = format!("`{tile}` isn't a tile around the core");
                return Err(DataError::new(file, field("fixed"), problem));
            }
        }
        for tile in &map.start {
            // Its terrain must not depend on the seed.
            let in_rings = || {
                let index = places.iter().position(|place| place == tile)?;
                map.rings.iter().flatten().nth(index.checked_sub(1)?)
            };
            let terrain = map.fixed.get(tile).or_else(in_rings);
            let blocked = terrain.is_some_and(|id| data.terrain[id].blocked);
            if tile.distance(Hex::CENTRE) != 1 || terrain.is_none() || blocked {
                let problem =
                    format!("`{tile}` must be next to the core, with land from `rings` or `fixed`");
                return Err(DataError::new(file, field("start"), problem));
            }
        }
        if let Some(sea) = &map.sea {
            check_terrain(file, &field("sea"), sea, &data.terrain)?;
        }
        if let Some(river) = &map.river {
            check_terrain(file, &field("river.terrain"), &river.terrain, &data.terrain)?;
            check_terrain(
                file,
                &field("river.shallows"),
                &river.shallows,
                &data.terrain,
            )?;
            if !data.terrain[&river.terrain].blocked {
                let problem = "must be blocked, or it wouldn't cut anything off";
                return Err(DataError::new(file, field("river.terrain"), problem));
            }
            if !places.contains(&river.beyond) || river_course(map, river, &mut 0).is_none() {
                let problem = "has no way from coast to coast";
                return Err(DataError::new(file, field("river"), problem));
            }
        }
        for wanted in map.mix.keys() {
            check_terrain(file, &field("mix"), wanted, &data.terrain)?;
        }
        if map.mix.values().all(|&weight| weight == 0) {
            return Err(DataError::new(
                file,
                field("mix"),
                "must have a weight above 0",
            ));
        }
        validate_parts(id, map, &places, data)?;
    }
    Ok(())
}

/// Walls, and what is dealt out between them.
fn validate_parts(
    id: &str,
    map: &MapSpec,
    land: &[Hex],
    data: &SourceData,
) -> Result<(), DataError> {
    let file = DataFiles::MAPS;
    let err = |name: &str, problem: &str| {
        let field = format!("{id}.{name}");
        Err(DataError::new(file, field, problem))
    };
    if map.walls.is_empty() {
        if !map.places.is_empty() || map.banks.is_some() {
            return err("walls", "is missing, and `places` and `banks` need it");
        }
        return Ok(());
    }
    if map.river.is_some() || !map.fixed.is_empty() {
        return err("walls", "can't be combined with `river` or `fixed`");
    }
    let rings = u32::try_from(map.rings.len()).unwrap_or(u32::MAX);
    let mut taken = BTreeSet::new();
    let mut names = BTreeSet::new();
    for wall in &map.walls {
        let field = format!("{id}.walls");
        check_terrain(file, &field, &wall.terrain, &data.terrain)?;
        if !data.terrain[&wall.terrain].blocked {
            return err("walls", "must be blocked, or it wouldn't cut anything off");
        }
        if !names.insert(&wall.terrain) {
            return err("walls", "has the same terrain twice");
        }
        for tile in &wall.course {
            if !land.contains(tile) || tile.distance(Hex::CENTRE) <= rings || !taken.insert(tile) {
                let problem = format!("`{tile}` isn't free land");
                return err("walls", &problem);
            }
        }
    }
    let behind: BTreeSet<Option<&str>> = behind(map).into_values().collect();
    if behind.len() != map.walls.len() + 1 {
        return err("walls", "must each cut off a part of the island");
    }
    for place in &map.places {
        check_terrain(file, &format!("{id}.places"), &place.terrain, &data.terrain)?;
        if place.in_sight && place.beyond.is_none() {
            return err("places", "with `in_sight` also need `beyond`");
        }
    }
    if let Some(banks) = &map.banks {
        let field = format!("{id}.banks.terrain");
        check_terrain(file, &field, &banks.terrain, &data.terrain)?;
        if !names.contains(&banks.along) {
            return err("banks.along", "isn't one of the walls");
        }
    }
    if deal(map, map.seed).is_none() {
        return err("places", "don't all have room");
    }
    Ok(())
}

fn check_terrain(file: &str, field: &str, id: &str, terrain: &Terrains) -> Result<(), DataError> {
    if terrain.contains_key(id) {
        return Ok(());
    }
    let problem = format!("`{id}` is not in terrain.toml");
    Err(DataError::new(file, field, problem))
}

fn check_cost(file: &str, field: &str, cost: &PerResource<Amount>) -> Result<(), DataError> {
    if *cost == PerResource::default() {
        return Err(DataError::new(file, field, "must not be free"));
    }
    Ok(())
}

/// Rates must be a whole number of millionths per tick.
fn check_rate(file: &str, field: &str, rate: &PerResource<Amount>) -> Result<(), DataError> {
    for (resource, amount) in rate.each() {
        check_per_tick(file, &format!("{field}.{resource}"), *amount)?;
    }
    Ok(())
}

fn check_per_tick(file: &str, field: &str, rate: Amount) -> Result<(), DataError> {
    if rate.micros() % TICKS_PER_SECOND == 0 {
        return Ok(());
    }
    let problem = "has more than 5 decimals, so it isn't exact per tick";
    Err(DataError::new(file, field, problem))
}

fn check_cost_table(
    field: &str,
    table: &PerResource<Vec<i64>>,
    first: &PerResource<Amount>,
    len: u16,
) -> Result<(), DataError> {
    for ((name, table), (_, first)) in table.each().into_iter().zip(first.each()) {
        check_table(&format!("{field}.{name}"), table, *first, len)?;
    }
    Ok(())
}

fn check_table(field: &str, entries: &[i64], first: Amount, len: u16) -> Result<(), DataError> {
    let err = |problem: String| Err(DataError::new(DataFiles::TABLES, field, problem));
    if entries.len() != usize::from(len) {
        let found = entries.len();
        return err(format!(
            "has {found} entries, expected {len}; run `cargo xtask tables`"
        ));
    }
    if entries.first() != Some(&first.micros()) {
        return err("doesn't start at the base value; run `cargo xtask tables`".into());
    }
    if let Some(bad) = entries.iter().find(|&&e| Amount::from_micros(e).is_none()) {
        return err(format!("{bad} is outside 0 to 1e12 units"));
    }
    if !entries.is_sorted() {
        return err("must never decrease".into());
    }
    Ok(())
}
