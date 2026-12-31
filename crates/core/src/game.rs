//! Game state and the actions that change it.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

#[cfg(feature = "dev")]
use crate::income::stock_after;
use crate::income::{income_stops_at, per_second, per_tick, percent_of, soft_cap};
use crate::map::SharedMap;
use crate::scouts::Scouts;
use crate::tutorial::Progress;
use crate::{
    Amount, Bonuses, CoreLevel, Effect, GameData, Hex, Loose, PerResource, Ruins, RuinsPrize,
    ScoutsView, Spending, Step, Victory, generate, shore,
};

#[derive(Clone, Debug)]
pub struct Game {
    /// Shared, because it is big and copies of a game are made all the time.
    data: Arc<GameData>,
    state: State,
    /// Follows from `state.meta.upgrades`.
    bonuses: Bonuses,
}

/// Everything that a save contains.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct State {
    pub(crate) meta: Meta,
    pub(crate) run: Run,
}

/// Kept from run to run.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Meta {
    /// By map id.
    pub(crate) revealed: BTreeMap<String, BTreeSet<Hex>>,
    /// Not spent yet.
    pub(crate) relics: u32,
    /// Brought home by earlier runs, and not spent yet.
    #[serde(default, skip_serializing_if = "Amount::is_zero")]
    pub(crate) gold: Amount,
    /// Level by upgrade id. Never 0.
    pub(crate) upgrades: BTreeMap<String, u16>,
    /// How often the player has set sail.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub(crate) sailed: u32,
    /// The highest level of the core in any run. 0 until the first upgrade.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub(crate) best_core_level: u32,
    #[serde(default, skip_serializing_if = "Progress::is_new")]
    pub(crate) tutorial: Progress,
    /// Scouts do nothing without orders.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) scouts_wait: bool,
    /// Whether dev cheats were ever used. Left out of normal saves.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) cheated: bool,
    /// What the upgrades have really cost, because prices change. Together with
    /// what isn't spent yet, this is all that the player ever earned.
    #[serde(default, skip_serializing_if = "Treasure::is_empty")]
    pub(crate) spent: Treasure,
    /// The part of `spent` for the upgrade that wins the game, which nobody can
    /// take back.
    #[serde(default, skip_serializing_if = "Treasure::is_empty")]
    pub(crate) spent_to_win: Treasure,
    /// `refunds` in `economy.toml` when the upgrades were bought.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub(crate) refunds: u32,
    /// The run that replaces a lost one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) restart: Option<Restart>,
    /// The ticks of all runs before this one.
    #[serde(default, skip_serializing_if = "is_none_yet")]
    pub(crate) played: u64,
    /// Stays, even if the upgrade that gave it is taken away.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) won: Option<Victory>,
}

/// What is kept from run to run and buys upgrades.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Treasure {
    pub relics: u32,
    pub gold: Amount,
}

impl Treasure {
    pub(crate) fn is_empty(&self) -> bool {
        *self == Treasure::default()
    }

    pub(crate) fn plus(self, other: Treasure) -> Treasure {
        Treasure {
            relics: self.relics.saturating_add(other.relics),
            gold: self.gold.saturating_add(other.gold),
        }
    }

    fn minus(self, other: Treasure) -> Treasure {
        Treasure {
            relics: self.relics.saturating_sub(other.relics),
            gold: self.gold.saturating_sub(other.gold),
        }
    }
}

/// A run that starts with what a lost one had produced. In `Meta`, so that it
/// belongs to what the new run started with, and replays know about it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Restart {
    pub(crate) map: String,
    pub(crate) seed: u32,
    pub(crate) stock: PerResource<Amount>,
    /// The player is at the shrine first, and the next run gets the stock.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) waits: bool,
}

impl Meta {
    pub(crate) fn new(data: &GameData) -> Meta {
        Meta {
            refunds: data.economy.refunds,
            ..Meta::default()
        }
    }

    /// Games from before `spent` or `spent_to_win` was counted: works it out from
    /// today's prices.
    pub(crate) fn count_spent(&mut self, data: &GameData) {
        let today = |only_to_win: bool| {
            let known = self.upgrades.iter().filter_map(|(id, &level)| {
                let upgrade = data.upgrades.get(id)?;
                (upgrade.wins() || !only_to_win).then(|| upgrade.price_of(level))
            });
            known.fold(Treasure::default(), Treasure::plus)
        };
        let (all, to_win) = (today(false), today(true));
        if self.spent.is_empty() {
            self.spent = all;
        }
        if self.spent_to_win.is_empty() {
            self.spent_to_win = to_win;
        }
    }
}

fn is_zero(number: &u32) -> bool {
    *number == 0
}

#[allow(clippy::trivially_copy_pass_by_ref)] // serde wants it like this.
fn is_none_yet(ticks: &u64) -> bool {
    *ticks == 0
}

/// Replaced by a new one after setting sail.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Run {
    pub(crate) map_id: String,
    pub(crate) seed: u32,
    /// Saved in full, so that changing `maps.toml` can't break old saves.
    pub(crate) map: SharedMap,
    pub(crate) tick: u64,
    /// Includes the core.
    pub(crate) owned: BTreeSet<Hex>,
    /// Land that the run started with, apart from the core.
    pub(crate) given: BTreeSet<Hex>,
    /// Starts at 1.
    pub(crate) core_level: u16,
    /// Ruins that have become ordinary land. `map` still has them as ruins.
    pub(crate) claimed_ruins: BTreeSet<Hex>,
    pub(crate) buildings: BTreeMap<Hex, Placed>,
    pub(crate) stock: PerResource<Amount>,
    pub(crate) faith: Amount,
    /// Income actually received, also in the lost run that this one replaces.
    pub(crate) total_produced: PerResource<Amount>,
    /// Set sail. Now is the time to buy upgrades and start the next run.
    pub(crate) ended: bool,
    /// What this run started with, and every action so far, so that any save
    /// can be replayed.
    pub(crate) start: Meta,
    #[cfg_attr(
        not(feature = "dev"),
        serde(deserialize_with = "crate::save::steps_without_cheats")
    )]
    pub(crate) steps: Vec<Step>,
    #[serde(default, skip_serializing_if = "Scouts::is_none")]
    pub(crate) scouts: Scouts,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Placed {
    pub(crate) building: String,
    pub(crate) level: u16,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Action {
    Claim {
        tile: Hex,
    },
    Build {
        tile: Hex,
        building: String,
    },
    /// A building, or the core.
    Upgrade {
        tile: Hex,
    },
    /// Several levels of a building at once, for the same price as one by one.
    UpgradeTo {
        tile: Hex,
        level: u16,
    },
    /// Leaves the tile empty. Free, but nothing is refunded.
    Destroy {
        tile: Hex,
    },
    /// Gives an empty tile back, so that the next claim is cheaper again.
    /// Nothing is refunded.
    Surrender {
        tile: Hex,
    },
    /// Earns relics and leaves ordinary land. Only on land you own.
    ClaimRuins {
        tile: Hex,
    },
    /// Sends a scout there. Without a free one, the order waits.
    OrderScout {
        tile: Hex,
    },
    /// Sends this scout there, instead of what it was ordered to do before.
    MoveScout {
        scout: u32,
        tile: Hex,
    },
    /// Orders for all known ruins with loose relics, as many as can wait.
    OrderRuins,
    CancelOrder {
        tile: Hex,
    },
    /// Whether scouts explore and fetch without orders. Stays for later runs.
    SetAutoScouts {
        on: bool,
    },
    /// Ends the run and collects its relics.
    SetSail,
    /// Only between runs.
    BuyUpgrade {
        upgrade: String,
    },
    /// Takes back all upgrades and returns what they really cost. Only between
    /// runs. What won the game stays.
    ResetUpgrades,
    /// Only between runs.
    StartRun {
        map: String,
    },
    /// Clicks a hint of the tutorial away, or finishes it at its last step.
    DismissHint {
        step: String,
    },
    /// Shows or hides the tutorial.
    SetTutorial {
        on: bool,
    },
    #[cfg(feature = "dev")]
    Cheat {
        cheat: crate::Cheat,
    },
}

/// What came of waiting for a purchase.
#[cfg(feature = "dev")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Waited {
    Bought,
    TooLate,
    /// It would never be affordable.
    Never,
}

/// Why an action isn't possible.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Reason {
    /// Also given for positions outside the map, so it doesn't leak the edge.
    Hidden,
    AlreadyOwned,
    NotOwned,
    NotAdjacent,
    /// Farther from the core than its level allows.
    TooFar {
        /// The level that reaches it.
        core_level: u16,
    },
    /// Free claims have to be used first, and this isn't within their distance.
    FreeLandFirst {
        left: usize,
        within: u32,
    },
    /// The terrain can't be claimed.
    Blocked,
    /// The core can't be built on or destroyed.
    IsCore,
    UnknownBuilding,
    HasBuilding,
    NoBuilding,
    WrongTerrain,
    NoRuins,
    MaxLevel,
    /// Needs an upgrade from the shrine first.
    Locked {
        upgrade: String,
    },
    /// Some buildings need a core that has this level in this run.
    CoreTooLow {
        core_level: u16,
    },
    /// Some upgrades need this many relics to be spent on others first.
    TooFewSpent {
        needed: u32,
    },
    /// A run has to be worth this many relics before it can end.
    TooFewRelics {
        needed: u32,
    },
    /// Setting sail needs one.
    NoHarbour,
    /// A bridge there would only lead to land that you can claim anyway.
    NoOtherSide,
    /// Without this tile, there would be no way to some of your land.
    CutsOff,
    /// You started with this tile, or have claimed its ruins.
    KeptForGood,
    /// There can only be one of these in a run.
    OnlyOne,
    NoScouts,
    /// No scout can walk there.
    NoWay,
    AlreadyOrdered,
    NotOrdered,
    /// No more than this many orders can wait.
    TooManyOrders {
        most: u32,
    },
    /// No known ruins have loose relics that aren't ordered yet.
    NothingLoose,
    /// The run has ended, and the next one hasn't started.
    RunEnded,
    /// Only possible between runs.
    RunNotEnded,
    /// There are no upgrades to take back.
    NoUpgrades,
    UnknownUpgrade,
    UnknownMap,
    UnknownHint,
    NotEnoughRelics {
        missing: u32,
    },
    NotEnoughGold {
        missing: Amount,
    },
    CannotAfford {
        missing: PerResource<Amount>,
    },
}

/// What the player can see of a tile.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TileView {
    pub terrain: String,
    pub owned: bool,
    pub building: Option<BuildingView>,
    /// What there is for scouts.
    pub loose: Option<Loose>,
    /// Its ruins have been claimed, also if scouts still have something to
    /// fetch there.
    pub claimed: bool,
    /// See [`shore`]. It counts land that can't be seen yet, so that the banks
    /// don't change later.
    pub shore: Option<Vec<usize>>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct BuildingView {
    pub building: String,
    pub level: u16,
    /// Extra income from neighbours, in percent.
    pub boost: u32,
    /// What a town hall adds to all income, in percent.
    pub adds: u32,
    /// How much better it is for standing on claimed ruins, in percent.
    pub on_ruins: u32,
    /// `None` at the highest level.
    pub upgrade_cost: Option<PerResource<Amount>>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CoreView {
    pub level: u16,
    pub max_level: usize,
    /// How many tiles away from the core land can be claimed.
    pub claim_distance: u32,
    /// `None` at the highest level.
    pub upgrade_cost: Option<PerResource<Amount>>,
    /// Ids of the buildings that the next level allows.
    pub opens: Vec<String>,
}

/// New values for whatever may have changed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Diff {
    pub tick: u64,
    pub stock: PerResource<Amount>,
    pub cap: PerResource<Amount>,
    /// At this moment, after the soft cap.
    pub income_per_second: PerResource<Amount>,
    /// Before the soft cap.
    pub full_income_per_second: PerResource<Amount>,
    /// What the markets do per second, not counted in the income.
    pub trade: Option<Trade>,
    pub relics: Relics,
    pub core: CoreView,
    /// The run has ended, so nothing happens until the next one starts.
    pub ended: bool,
    /// `None` when there is nothing left to claim.
    pub claim_cost: Option<PerResource<Amount>>,
    /// Cost of a new building, by building id.
    pub build_costs: BTreeMap<String, PerResource<Amount>>,
    /// Land that is too far for the core, but near a watchtower. Also places
    /// that the player can't see, or that aren't on the map.
    pub watched: BTreeSet<Hex>,
    /// `None` without scouts.
    pub scouts: Option<ScoutsView>,
    pub tiles: BTreeMap<Hex, TileView>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Relics {
    /// Not spent yet, from earlier runs.
    pub owned: u32,
    /// Not spent yet, from earlier runs.
    pub gold: Amount,
    /// How many a run must give before it can end.
    pub needed: u32,
    /// What setting sail now gives for the churches themselves.
    pub from_churches: u32,
    /// What setting sail now gives for the ruins you claimed.
    pub from_ruins: u32,
    /// What scouts have brought home in this run.
    pub from_scouts: u32,
    /// What setting sail now gives for the level of the core.
    pub from_core: u32,
    /// How many of each those are.
    pub churches: usize,
    pub ruins: usize,
    /// What setting sail now gives for the faith churches have made.
    pub from_faith: u32,
    /// All faith made in this run.
    pub faith: Amount,
    pub faith_per_second: Amount,
    /// The part of `faith` that counts towards the next relic.
    pub towards_next: Amount,
    /// What the next relic needs. `None` if there are no more.
    pub next_needs: Option<Amount>,
    /// Until faith gives one more. `None` if it never will.
    pub next_in_ticks: Option<u64>,
}

impl Relics {
    /// What setting sail now gives, apart from faith.
    fn without_faith(&self) -> u32 {
        self.from_churches
            .saturating_add(self.from_ruins)
            .saturating_add(self.from_scouts)
            .saturating_add(self.from_core)
    }
}

/// What a purchase does. Only its effect, so before the soft cap.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Preview {
    pub cost: PerResource<Amount>,
    /// For land that the core doesn't reach.
    pub far: Option<Far>,
    /// What a new booster adds at level 1 to those next to it, in percent.
    pub gives: Option<u32>,
    pub before: Totals,
    pub after: Totals,
}

/// Whether the stores have room to save up for a price.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Room {
    /// Up to the cap, or already there.
    Fits,
    /// Above the cap, where less and less comes in.
    Slowly,
    /// Income stops before there is enough.
    Never,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Far {
    /// Beyond the reach of the core and the watchtowers.
    pub steps: u16,
    /// How many times the price of near land it costs because of that.
    pub times: Amount,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Totals {
    pub income_per_second: PerResource<Amount>,
    pub cap: PerResource<Amount>,
    pub faith_per_second: Amount,
    /// What setting sail would give, apart from faith.
    pub relics: u32,
    pub claim_distance: u32,
    /// Like `Diff::watched`.
    pub watched: BTreeSet<Hex>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnknownMap(pub String);

impl fmt::Display for UnknownMap {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "there is no map called `{}`", self.0)
    }
}

impl std::error::Error for UnknownMap {}

fn less(cost: &PerResource<Amount>, discount: u32) -> PerResource<Amount> {
    cost.map(|amount| less_of(amount, discount))
}

fn less_of(amount: Amount, discount: u32) -> Amount {
    percent_of(amount, 100_u32.saturating_sub(discount))
}

/// Rounds after each step, like the tables.
fn grown(cost: &PerResource<Amount>, growth: Amount, steps: u16) -> PerResource<Amount> {
    cost.map(|amount| amount.grown(growth, steps))
}

/// What a price that has grown `steps` times by `growth` would be if each step
/// had added this many percent less.
fn grown_slower(
    cost: &PerResource<Amount>,
    growth: Amount,
    percent: u32,
    steps: usize,
) -> PerResource<Amount> {
    if percent == 0 {
        return cost.clone();
    }
    cost.map(|amount| one_grown_slower(amount, growth, percent, steps))
}

fn one_grown_slower(amount: Amount, growth: Amount, percent: u32, steps: usize) -> Amount {
    // The tables stop at the highest amount, so it may have grown fewer times.
    if percent == 0 || amount == Amount::MAX {
        return amount;
    }
    let one = Amount::from_micros(Amount::UNIT).unwrap_or(Amount::MAX);
    let added = growth.saturating_sub(one);
    let slower = less_of(added, percent).saturating_add(one);
    let [from, to] = [growth, slower].map(|factor| i128::from(factor.micros()));
    let micros = (0..steps).fold(i128::from(amount.micros()), |micros, _| {
        (micros * to + from / 2) / from
    });
    let micros = i64::try_from(micros).unwrap_or(i64::MAX);
    Amount::from_micros(micros).unwrap_or(Amount::MAX)
}

impl Game {
    /// Pass the seed from `maps.toml` for the normal layout.
    pub fn new(
        data: impl Into<Arc<GameData>>,
        map_id: &str,
        seed: u32,
    ) -> Result<Game, UnknownMap> {
        let data = data.into();
        let spec = data
            .maps
            .get(map_id)
            .ok_or_else(|| UnknownMap(map_id.to_owned()))?;
        let (map, given) = (generate(spec, seed), spec.start.clone());
        let meta = Meta::new(&data);
        Ok(Game::on_map(data, map_id, seed, map, given, meta))
    }

    /// Starts a run on an existing layout, which must fit `data`. If
    /// `meta.restart` waits, this is the shrine before that run.
    pub(crate) fn on_map(
        data: Arc<GameData>,
        map_id: &str,
        seed: u32,
        map: impl Into<SharedMap>,
        given: BTreeSet<Hex>,
        mut meta: Meta,
    ) -> Game {
        let bonuses = Bonuses::new(&data.upgrades, &meta.upgrades);
        let start = meta.clone();
        meta.count_spent(&data);
        let waits = meta.restart.as_ref().is_some_and(|restart| restart.waits);
        let restart = if waits { None } else { meta.restart.take() };
        let produced = restart.map(|restart| restart.stock).unwrap_or_default();
        let own_stock = data.economy.starting_stock.plus(&bonuses.starting_stock);
        let run = Run {
            map_id: map_id.to_owned(),
            seed,
            map: map.into(),
            tick: 0,
            owned: BTreeSet::new(),
            given: given.clone(),
            core_level: 1,
            claimed_ruins: BTreeSet::new(),
            buildings: BTreeMap::new(),
            stock: own_stock.plus(&produced),
            faith: Amount::ZERO,
            total_produced: produced,
            ended: waits,
            start,
            steps: Vec::new(),
            scouts: Scouts::default(),
        };
        let mut game = Game {
            data,
            state: State { meta, run },
            bonuses,
        };
        // The map may have changed since the last run on it, or is another one
        // each time.
        let map = &game.state.run.map;
        let spec = game.data.maps.get(map_id);
        let is_new = spec.is_some_and(crate::MapSpec::is_dealt_anew);
        if let Some(revealed) = game.state.meta.revealed.get_mut(map_id) {
            revealed.retain(|tile| !is_new && map.contains_key(tile));
        }
        game.take(Hex::CENTRE);
        for tile in given {
            game.take(tile);
        }
        game.hear_rumours();
        game.wake_scouts(0);
        game
    }

    /// `state` must have been checked against `data`.
    pub(crate) fn from_state(data: Arc<GameData>, mut state: State) -> Game {
        state.meta.count_spent(&data);
        let bonuses = Bonuses::new(&data.upgrades, &state.meta.upgrades);
        Game {
            data,
            state,
            bonuses,
        }
    }

    #[cfg(test)]
    pub(crate) fn state_mut(&mut self) -> &mut State {
        &mut self.state
    }

    pub(crate) fn meta_mut(&mut self) -> &mut Meta {
        &mut self.state.meta
    }

    pub(crate) fn scouts_mut(&mut self) -> &mut Scouts {
        &mut self.state.run.scouts
    }

    pub(crate) fn state(&self) -> &State {
        &self.state
    }

    pub(crate) fn shared_data(&self) -> Arc<GameData> {
        self.data.clone()
    }

    pub fn tick(&self) -> u64 {
        self.state.run.tick
    }

    pub fn map_id(&self) -> &str {
        &self.state.run.map_id
    }

    pub fn seed(&self) -> u32 {
        self.state.run.seed
    }

    pub fn stock(&self) -> &PerResource<Amount> {
        &self.state.run.stock
    }

    pub fn total_produced(&self) -> &PerResource<Amount> {
        &self.state.run.total_produced
    }

    /// Every tile the player can see.
    pub fn tiles(&self) -> BTreeMap<Hex, TileView> {
        self.tile_views(self.revealed())
    }

    /// Cost of the next claim on ordinary land, or `None` when only blocked
    /// tiles are left.
    pub fn claim_cost(&self) -> Option<PerResource<Amount>> {
        let mut unowned = self
            .state
            .run
            .map
            .keys()
            .filter(|t| !self.state.run.owned.contains(t));
        if unowned.all(|&tile| self.is_closed(tile)) {
            return None;
        }
        if self.free_claims_left() > 0 {
            return Some(PerResource::default());
        }
        self.paid_claim_cost(self.claims())
    }

    /// The core and the land you start with weren't claimed.
    fn claims(&self) -> usize {
        self.state.run.owned.len() - 1 - self.state.run.given.len()
    }

    fn free_claims_left(&self) -> usize {
        (self.bonuses.free_claims as usize).saturating_sub(self.claims())
    }

    /// The price of a claim that isn't free, within the core's reach, after this
    /// many others.
    fn paid_claim_cost(&self, claims: usize) -> Option<PerResource<Amount>> {
        // Free claims don't make the others more expensive.
        let paid = claims.saturating_sub(self.bonuses.free_claims as usize);
        let cost = self.data.tables.claim.entry_or_last(paid)?;
        let growth = self.data.costs.claim.growth;
        let cost = grown_slower(&cost, growth, self.bonuses.claim_growth, paid);
        Some(less(&cost, self.bonuses.claim_discount))
    }

    /// What claiming this tile costs after claiming this many others first,
    /// whether or not it is possible.
    pub fn claim_cost_of(&self, tile: Hex, others: usize) -> Option<PerResource<Amount>> {
        let near = self.data.economy.free_claims_within;
        let can_be_free = near.is_none_or(|near| tile.distance(Hex::CENTRE) <= near);
        if self.free_claims_left() > others && can_be_free {
            return Some(PerResource::default());
        }
        let cost = self.paid_claim_cost(self.claims().saturating_add(others))?;
        match self.data.economy.distance_growth {
            Some(growth) => Some(grown(&cost, growth, self.steps_beyond(tile))),
            None => Some(cost),
        }
    }

    /// How far beyond the reach of the core and the watchtowers a tile is.
    /// Water next to your land is never too far, because the ocean is around
    /// everything.
    pub(crate) fn steps_beyond(&self, tile: Hex) -> u16 {
        let distance = tile.distance(Hex::CENTRE);
        let reach = self.core().claim_distance;
        if distance <= reach || self.is_blocked(tile) {
            return 0;
        }
        let towers = self.state.run.buildings.iter().filter_map(|(at, placed)| {
            let tower = self.data.buildings[&placed.building].watchtower.as_ref()?;
            (at.distance(tile) <= tower.near).then_some(tower.farther)
        });
        let mut reach = reach.saturating_add(towers.max().unwrap_or(0));
        if self.state.run.scouts.walked.contains(&tile) {
            reach = reach.saturating_add(self.bonuses.scouts.trails);
        }
        u16::try_from(distance.saturating_sub(reach)).unwrap_or(u16::MAX)
    }

    /// Whether free claims have to be used before this tile can be claimed.
    fn waits_for_free_claims(&self, tile: Hex) -> Option<Reason> {
        let within = self.data.economy.free_claims_within?;
        let left = self.free_claims_left();
        if left == 0 || tile.distance(Hex::CENTRE) <= within {
            return None;
        }
        // Unless there is nothing left to use them on.
        let near = self.state.run.map.keys().filter(|other| {
            other.distance(Hex::CENTRE) <= within
                && !self.state.run.owned.contains(other)
                && !self.is_blocked(**other)
        });
        let mut near = near.filter(|other| self.is_next_to_yours(**other));
        near.next()?;
        Some(Reason::FreeLandFirst { left, within })
    }

    /// Cost of a new building. `building` must exist in the data.
    fn build_cost(&self, building: &str) -> PerResource<Amount> {
        let placed = self.state.run.buildings.values();
        let count = placed.filter(|p| p.building == building).count();
        let cost = self.data.tables.buildings[building]
            .build
            .entry_or_last(count)
            .expect("the table isn't empty");
        let own = self.data.buildings[building].growth.as_ref();
        let growth = own.map_or(self.data.costs.copies.growth, |own| own.copies);
        let slower = self.bonuses.copy_growth.get(building).copied();
        let cost = grown_slower(&cost, growth, slower.unwrap_or(0), count);
        self.discounted(building, &cost)
    }

    /// What it costs to bring a building from this level to the next. `None` if
    /// that is the highest. `building` must exist in the data.
    pub fn level_cost(&self, building: &str, level: u16) -> Option<PerResource<Amount>> {
        let info = &self.data.buildings[building];
        if !info.has_levels() {
            return None;
        }
        let table = &self.data.tables.buildings[building].upgrade;
        let cost = table.entry(level.into())?;
        let own = info.growth.as_ref();
        let growth = own.map_or(self.data.costs.upgrade.growth, |own| own.upgrade);
        let slower = |cost: &_, steps| grown_slower(cost, growth, self.bonuses.level_growth, steps);
        // What only higher levels cost has grown fewer times than the rest.
        let later = info.later_upgrades.as_ref().and_then(|later| {
            let steps = level.checked_sub(later.from_level.saturating_sub(1))?;
            Some((grown(&later.cost, growth, steps), steps))
        });
        let cost = match later {
            Some((later, steps)) => {
                slower(&cost.minus(&later), level.into()).plus(&slower(&later, steps.into()))
            }
            None => slower(&cost, level.into()),
        };
        Some(self.discounted(building, &cost))
    }

    fn discounted(&self, building: &str, cost: &PerResource<Amount>) -> PerResource<Amount> {
        let percent = self.bonuses.discount.get(building);
        less(cost, percent.copied().unwrap_or(0))
    }

    /// The whole view: what a diff would be if everything had changed.
    pub fn view(&self) -> Diff {
        self.diff(self.revealed())
    }

    pub(crate) fn revealed(&self) -> impl Iterator<Item = Hex> {
        let revealed = self.state.meta.revealed.get(&self.state.run.map_id);
        revealed.into_iter().flatten().copied()
    }

    /// Whether an action is possible now, and if so, what it costs.
    pub fn check(&self, action: &Action) -> Result<PerResource<Amount>, Reason> {
        let cost = self.price(action)?;
        if let Some(missing) = self.state.run.stock.missing(&cost) {
            return Err(Reason::CannotAfford { missing });
        }
        let missing = self
            .relic_price(action)
            .saturating_sub(self.state.meta.relics);
        if missing > 0 {
            return Err(Reason::NotEnoughRelics { missing });
        }
        let price = self.gold_price(action);
        if price > self.state.meta.gold {
            let missing = price.saturating_sub(self.state.meta.gold);
            return Err(Reason::NotEnoughGold { missing });
        }
        Ok(cost)
    }

    /// So that nobody ends a run before it is worth it, or does it again and
    /// again for a few relics.
    fn check_sail(&self) -> Result<(), Reason> {
        let relics = self.relics();
        let needed = relics.needed;
        if relics.without_faith().saturating_add(relics.from_faith) < needed {
            return Err(Reason::TooFewRelics { needed });
        }
        // Older data has no harbours.
        if self.data.buildings.values().any(|b| b.harbour) && !self.has_harbour() {
            return Err(Reason::NoHarbour);
        }
        Ok(())
    }

    fn is_bridge(&self, building: &str) -> bool {
        self.data.buildings.get(building).is_some_and(|b| b.bridge)
    }

    fn is_unique(&self, building: &str) -> bool {
        let found = self.data.buildings.get(building);
        found.is_some_and(crate::Building::is_unique)
    }

    fn has_harbour(&self) -> bool {
        let mut placed = self.state.run.buildings.values();
        placed.any(|placed| self.data.buildings[&placed.building].harbour)
    }

    /// What an action costs in relics, if it is possible at all.
    fn relic_price(&self, action: &Action) -> u32 {
        let Action::BuyUpgrade { upgrade } = action else {
            return 0;
        };
        let costs = self.data.upgrades.get(upgrade).map(|u| &u.costs);
        let level = usize::from(self.upgrade_level(upgrade));
        costs.and_then(|c| c.get(level)).copied().unwrap_or(0)
    }

    /// What an action costs in gold that was brought home.
    fn gold_price(&self, action: &Action) -> Amount {
        let Action::BuyUpgrade { upgrade } = action else {
            return Amount::ZERO;
        };
        let level = self.upgrade_level(upgrade);
        let upgrade = self.data.upgrades.get(upgrade);
        upgrade.map_or(Amount::ZERO, |upgrade| upgrade.gold_cost(level))
    }

    /// What an action costs, apart from relics and gold, whether or not that is
    /// affordable. Fails if it isn't possible for any other reason.
    pub(crate) fn price(&self, action: &Action) -> Result<PerResource<Amount>, Reason> {
        let between_runs = match action {
            Action::BuyUpgrade { .. } | Action::ResetUpgrades | Action::StartRun { .. } => true,
            Action::DismissHint { .. } | Action::SetTutorial { .. } => self.state.run.ended,
            #[cfg(feature = "dev")]
            Action::Cheat { .. } => self.state.run.ended,
            _ => false,
        };
        match (self.state.run.ended, between_runs) {
            (true, false) => return Err(Reason::RunEnded),
            (false, true) => return Err(Reason::RunNotEnded),
            _ => {}
        }
        match action {
            Action::Claim { tile } => self.claim_price(*tile),
            Action::Build { tile, building } => self.build_price(*tile, building),
            Action::Upgrade { tile } => self.upgrade_price(*tile),
            Action::UpgradeTo { tile, level } => {
                let placed = self.placed(*tile)?.ok_or(Reason::NoBuilding)?;
                self.cost_up_to(placed, *level).ok_or(Reason::MaxLevel)
            }
            Action::Destroy { tile } => self.destroy_price(*tile),
            Action::Surrender { tile } => self.surrender_price(*tile),
            Action::ClaimRuins { tile } => self.ruins_price(*tile),
            Action::OrderScout { tile } => self.check_order(*tile).map(|()| PerResource::default()),
            Action::MoveScout { scout, tile } => self
                .check_move(*scout, *tile)
                .map(|()| PerResource::default()),
            Action::OrderRuins | Action::SetAutoScouts { .. }
                if self.state.run.scouts.crew.is_empty() =>
            {
                Err(Reason::NoScouts)
            }
            Action::SetAutoScouts { .. } => Ok(PerResource::default()),
            Action::OrderRuins if self.ruins_to_order().is_empty() => Err(Reason::NothingLoose),
            Action::OrderRuins => Ok(PerResource::default()),
            Action::CancelOrder { tile } => {
                self.check_cancel(*tile).map(|()| PerResource::default())
            }
            Action::SetSail => self.check_sail().map(|()| PerResource::default()),
            Action::BuyUpgrade { upgrade } => {
                self.check_upgrade(upgrade).map(|()| PerResource::default())
            }
            Action::ResetUpgrades => {
                let mut upgrades = self.state.meta.upgrades.keys();
                if upgrades.all(|id| self.wins(id)) {
                    return Err(Reason::NoUpgrades);
                }
                Ok(PerResource::default())
            }
            Action::StartRun { map } => self.check_map(map).map(|()| PerResource::default()),
            Action::DismissHint { step } if self.dismissed_with(step).is_empty() => {
                Err(Reason::UnknownHint)
            }
            Action::DismissHint { .. } | Action::SetTutorial { .. } => Ok(PerResource::default()),
            #[cfg(feature = "dev")]
            Action::Cheat { cheat } => self.check_cheat(cheat).map(|()| PerResource::default()),
        }
    }

    /// What claiming, building, upgrading or destroying costs and would change, whether or not you
    /// can afford it, own the tile or have unlocked it. `None` if there is
    /// nothing to compare.
    pub fn preview(&self, action: &Action) -> Option<Preview> {
        self.preview_from(self.totals(), action)
    }

    /// The same, for whoever compares many actions: `before` is what
    /// [`Game::totals`] says now.
    pub fn preview_from(&self, before: Totals, action: &Action) -> Option<Preview> {
        let run = &self.state.run;
        let cost = match action {
            Action::Claim { tile } => {
                let open =
                    self.is_revealed(*tile) && !run.owned.contains(tile) && !self.is_closed(*tile);
                open.then(|| self.claim_cost_of(*tile, 0))?
            }
            Action::Build { tile, building } => {
                let free = self.is_revealed(*tile)
                    && *tile != Hex::CENTRE
                    && !run.buildings.contains_key(tile);
                // A second one would do nothing, because it can't be built.
                let unique = self.is_unique(building);
                let second = unique && run.buildings.values().any(|p| p.building == *building);
                (free && !second && self.data.buildings.contains_key(building))
                    .then(|| self.build_cost(building))
            }
            Action::Upgrade { tile: Hex::CENTRE } => self.core_upgrade_cost(),
            Action::Upgrade { tile } => self.upgrade_cost(run.buildings.get(tile)?),
            Action::UpgradeTo { tile, level } => self.cost_up_to(run.buildings.get(tile)?, *level),
            Action::ClaimRuins { tile } if self.is_revealed(*tile) => {
                self.ruins(*tile).map(|prize| prize.cost.clone())
            }
            Action::Destroy { tile } => run.buildings.get(tile).map(|_| PerResource::default()),
            _ => None,
        }?;
        let mut changed = self.without_history();
        changed.perform(action.clone());
        let far = match (action, self.data.economy.distance_growth) {
            (Action::Claim { tile }, Some(growth)) => {
                let steps = self.steps_beyond(*tile);
                let one = PerResource::default().map(|_: Amount| Amount::ONE);
                let times = grown(&one, growth, steps).timber;
                (steps > 0).then_some(Far { steps, times })
            }
            _ => None,
        };
        Some(Preview {
            cost,
            far,
            gives: match action {
                Action::Build { tile, building } => self.gives(*tile, building, 1),
                _ => None,
            },
            before,
            after: changed.totals(),
        })
    }

    /// A copy to try something on. The history can be long, and nothing in the
    /// rules depends on it.
    fn without_history(&self) -> Game {
        let run = &self.state.run;
        Game {
            data: self.data.clone(),
            state: State {
                meta: self.state.meta.clone(),
                run: Run {
                    map_id: run.map_id.clone(),
                    seed: run.seed,
                    map: run.map.clone(),
                    tick: run.tick,
                    owned: run.owned.clone(),
                    given: run.given.clone(),
                    core_level: run.core_level,
                    claimed_ruins: run.claimed_ruins.clone(),
                    buildings: run.buildings.clone(),
                    stock: run.stock.clone(),
                    faith: run.faith,
                    total_produced: run.total_produced.clone(),
                    ended: run.ended,
                    start: Meta::default(),
                    steps: Vec::new(),
                    scouts: run.scouts.clone(),
                },
            },
            bonuses: self.bonuses.clone(),
        }
    }

    pub fn totals(&self) -> Totals {
        let relics = self.relics();
        Totals {
            income_per_second: self.full_income().map(per_second),
            cap: self.cap(),
            faith_per_second: relics.faith_per_second,
            relics: relics.without_faith(),
            claim_distance: self.core().claim_distance,
            watched: self.watched(),
        }
    }

    /// Does the action, or changes nothing and says why.
    pub fn dispatch(&mut self, action: Action) -> Result<Diff, Reason> {
        let cost = self.check(&action)?;
        let relics = self.relic_price(&action);
        let gold = self.gold_price(&action);
        self.state.run.steps.push(Step {
            tick: self.state.run.tick,
            action: action.clone(),
        });
        self.state.run.stock = self.state.run.stock.minus(&cost);
        self.state.meta.relics = self.state.meta.relics.saturating_sub(relics);
        self.state.meta.gold = self.state.meta.gold.saturating_sub(gold);
        let changed = self.apply(action);
        let done = self.newly_done();
        self.state.meta.tutorial.done.extend(done);
        Ok(self.diff(changed))
    }

    /// Does an action that has been checked and paid for. Returns the tiles
    /// that may have changed.
    fn apply(&mut self, action: Action) -> Vec<Hex> {
        let mut changed = self.perform(action);
        changed.extend(self.wake_scouts(self.state.run.tick));
        changed
    }

    /// The same without scouts reacting to it.
    fn perform(&mut self, action: Action) -> Vec<Hex> {
        match action {
            Action::Claim { tile } => self.take(tile),
            Action::Build { tile, building } => {
                // So that you see where it leads.
                let mut changed = if self.is_bridge(&building) {
                    self.reveal_around(tile)
                } else {
                    Vec::new()
                };
                let placed = Placed { building, level: 1 };
                self.state.run.buildings.insert(tile, placed);
                changed.extend(self.with_neighbours(tile));
                changed
            }
            Action::Upgrade { tile: Hex::CENTRE } => {
                self.set_core_level(self.state.run.core_level + 1);
                Vec::new()
            }
            Action::Upgrade { tile } => {
                if let Some(placed) = self.state.run.buildings.get_mut(&tile) {
                    placed.level += 1;
                }
                self.with_neighbours(tile)
            }
            Action::UpgradeTo { tile, level } => {
                if let Some(placed) = self.state.run.buildings.get_mut(&tile) {
                    placed.level = level;
                }
                self.with_neighbours(tile)
            }
            Action::Destroy { tile } => {
                self.state.run.buildings.remove(&tile);
                self.with_neighbours(tile)
            }
            Action::Surrender { tile } => {
                self.state.run.owned.remove(&tile);
                vec![tile]
            }
            Action::ClaimRuins { tile } => {
                self.state.run.claimed_ruins.insert(tile);
                vec![tile]
            }
            Action::OrderScout { tile } => self.order_scout(tile),
            Action::MoveScout { scout, tile } => self.move_scout(scout, tile),
            Action::OrderRuins => {
                let mut changed = Vec::new();
                for tile in self.ruins_to_order() {
                    if self.check_order(tile).is_ok() {
                        changed.extend(self.order_scout(tile));
                    }
                }
                changed
            }
            Action::CancelOrder { tile } => self.cancel_order(tile),
            Action::SetAutoScouts { on } => self.set_auto_scouts(on),
            Action::SetSail => {
                let relics = self.relics();
                let earned = relics.without_faith().saturating_add(relics.from_faith);
                self.state.meta.relics = relics.owned.saturating_add(earned);
                let gold = self.state.run.stock.gold;
                self.state.meta.gold = self.state.meta.gold.saturating_add(gold);
                self.state.meta.sailed = self.state.meta.sailed.saturating_add(1);
                self.state.run.ended = true;
                Vec::new()
            }
            Action::BuyUpgrade { ref upgrade } => {
                let price = Treasure {
                    relics: self.relic_price(&action),
                    gold: self.gold_price(&action),
                };
                self.state.meta.spent = self.state.meta.spent.plus(price);
                if self.wins(upgrade) {
                    self.state.meta.spent_to_win = self.state.meta.spent_to_win.plus(price);
                    let runs = self.state.meta.sailed;
                    let ticks = self.state.meta.played.saturating_add(self.state.run.tick);
                    let now = Victory { runs, ticks };
                    self.state.meta.won.get_or_insert(now);
                }
                let level = self.upgrade_level(upgrade).saturating_add(1);
                self.set_upgrade(upgrade.clone(), level);
                Vec::new()
            }
            Action::ResetUpgrades => {
                let back = self.paid_for_upgrades();
                let mut upgrades = std::mem::take(&mut self.state.meta.upgrades);
                upgrades.retain(|id, _| self.wins(id));
                self.bonuses = Bonuses::new(&self.data.upgrades, &upgrades);
                let meta = &mut self.state.meta;
                meta.upgrades = upgrades;
                meta.spent = meta.spent.minus(back);
                meta.relics = meta.relics.saturating_add(back.relics);
                meta.gold = meta.gold.saturating_add(back.gold);
                Vec::new()
            }
            Action::StartRun { map } => {
                let mut meta = std::mem::take(&mut self.state.meta);
                meta.played = meta.played.saturating_add(self.state.run.tick);
                let spec = &self.data.maps[&map];
                let mut seed = spec.seed_after(meta.sailed);
                if let Some(restart) = &mut meta.restart {
                    restart.waits = false;
                    if restart.map == map && spec.uses(restart.seed) {
                        seed = restart.seed;
                    }
                }
                let (layout, given) = (generate(spec, seed), spec.start.clone());
                *self = Game::on_map(self.data.clone(), &map, seed, layout, given, meta);
                self.revealed().collect()
            }
            Action::DismissHint { step } => {
                let done = self.dismissed_with(&step);
                self.state.meta.tutorial.done.extend(done);
                Vec::new()
            }
            Action::SetTutorial { on } => {
                self.state.meta.tutorial.off = !on;
                Vec::new()
            }
            #[cfg(feature = "dev")]
            Action::Cheat { cheat } => self.apply_cheat(cheat),
        }
    }

    /// What is added counts as produced, so that presets show what a lost run
    /// gives back.
    #[cfg(feature = "dev")]
    fn cheat_stock(&mut self, stock: PerResource<Amount>) {
        let run = &mut self.state.run;
        run.total_produced = run.total_produced.plus(&stock.minus(&run.stock));
        run.stock = stock;
    }

    #[cfg(feature = "dev")]
    fn apply_cheat(&mut self, cheat: crate::Cheat) -> Vec<Hex> {
        use crate::Cheat;
        self.state.meta.cheated = true;
        match cheat {
            Cheat::Free { action } => self.apply(*action),
            Cheat::SetSail => self.apply(Action::SetSail),
            Cheat::SetStock { stock } => {
                self.cheat_stock(stock);
                Vec::new()
            }
            Cheat::Fill { caps } => {
                let fill = |cap| crate::income::times(cap, caps);
                let mut stock = self.cap().map(fill);
                // Gold only exists where it is made.
                if self.full_income().gold == Amount::ZERO {
                    stock.gold = self.state.run.stock.gold;
                }
                self.cheat_stock(stock);
                Vec::new()
            }
            Cheat::RevealAll => {
                let all: Vec<Hex> = self.state.run.map.keys().copied().collect();
                let map_id = self.state.run.map_id.clone();
                let revealed = self.state.meta.revealed.entry(map_id).or_default();
                revealed.extend(&all);
                all
            }
            Cheat::HurryScouts => self.hurry_scouts(),
            Cheat::Own { tile } => self.take(tile),
            Cheat::JumpInTutorial { step } => {
                let steps = self.data.tutorial.steps.iter();
                let before = steps.take_while(|other| other.id != step);
                self.state.meta.tutorial = Progress {
                    // Hints only depend on `when`.
                    done: before
                        .filter(|step| step.when.is_none())
                        .map(|step| step.id.clone())
                        .collect(),
                    off: false,
                };
                Vec::new()
            }
            Cheat::SetRelics { relics } => {
                self.state.meta.relics = relics;
                Vec::new()
            }
            Cheat::SetGold { gold } => {
                self.state.meta.gold = gold;
                Vec::new()
            }
            Cheat::SetCoreLevel { level } => {
                self.set_core_level(level);
                Vec::new()
            }
            Cheat::SetFaith { faith } => {
                self.state.run.faith = faith;
                Vec::new()
            }
            Cheat::SetSailed { runs } => {
                self.state.meta.sailed = runs;
                Vec::new()
            }
            Cheat::SetUpgrade { upgrade, level } => {
                // As if it was bought, so that losing it gives relics back.
                let found = &self.data.upgrades[&upgrade];
                let before = found.price_of(self.upgrade_level(&upgrade));
                let spent = self.state.meta.spent.minus(before);
                self.state.meta.spent = spent.plus(found.price_of(level));
                if found.wins() {
                    self.state.meta.spent_to_win = found.price_of(level);
                }
                self.set_upgrade(upgrade, level);
                // It may help you see further, and change what buildings show.
                let owned: Vec<Hex> = self.state.run.owned.iter().copied().collect();
                for tile in owned {
                    self.reveal_around(tile);
                }
                self.revealed().collect()
            }
            Cheat::Place {
                tile,
                building,
                level,
            } => {
                let mut changed = self.take(tile);
                let placed = Placed { building, level };
                self.state.run.buildings.insert(tile, placed);
                changed.extend(self.with_neighbours(tile));
                changed
            }
        }
    }

    /// Waits until it can pay for the action, and does it. For tools that play
    /// thousands of runs. Purchases happen `pause` ticks from now at the
    /// earliest, only at multiples of `look`, and before `end`. Nothing changes
    /// if it can't.
    #[cfg(feature = "dev")]
    pub fn buy_when_possible(
        &mut self,
        action: &Action,
        pause: u64,
        look: u64,
        end: u64,
    ) -> Result<Waited, Reason> {
        let cost = self.price(action)?;
        let earliest = self.state.run.tick.saturating_add(pause);
        let income = self.full_income();
        let cap = self.cap();
        // Nothing at all comes in at three times the cap.
        let fits = |cost: Amount, cap: Amount| cost.micros() / 5 * 2 <= cap.micros();
        let market = self.market();
        // A market brings in everything but gold.
        let comes = |resource: &str, income: Amount| {
            income > Amount::ZERO || (market.percent > 0 && resource != "gold")
        };
        let hopeless = (cost.each().into_iter())
            .zip(cap.each())
            .zip(income.each())
            .zip(self.state.run.stock.each())
            .any(|(((cost, cap), income), stock)| {
                cost.1 > stock.1 && (!comes(cost.0, *income.1) || !fits(*cost.1, *cap.1))
            });
        if hopeless {
            return Ok(Waited::Never);
        }
        let start = self.state.run.tick;
        let mut tick = start;
        let mut stock = self.state.run.stock.clone();
        if market.percent == 0 {
            // Then no resource depends on another, and each can jump ahead.
            let most = end.saturating_sub(start);
            let mut wait = pause;
            for (((_, stock), (_, cost)), ((_, income), (_, cap))) in stock
                .each()
                .into_iter()
                .zip(cost.each())
                .zip(income.each().into_iter().zip(cap.each()))
            {
                let (ticks, reached) = stock_after(*income, *stock, *cap, most, Some(*cost));
                if reached < *cost {
                    return Ok(Waited::TooLate);
                }
                wait = wait.max(ticks);
            }
            tick = start.saturating_add(wait).next_multiple_of(look);
            if tick > start && tick > end {
                return Ok(Waited::TooLate);
            }
            let ticks = tick - start;
            let rates = income.zip(&cap, |income, cap| (income, cap));
            stock = stock.zip(&rates, |stock, (income, cap)| {
                stock_after(income, stock, cap, ticks, None).1
            });
        }
        while tick < earliest || !tick.is_multiple_of(look) || stock.missing(&cost).is_some() {
            if tick >= end {
                return Ok(Waited::TooLate);
            }
            let received = after_soft_cap(&income, &stock, &cap);
            stock = stock.plus(&received);
            if let Some(trade) = trade(&market, &received, &stock, &cap) {
                stock = stock.minus(&trade.sold).plus(&trade.bought);
            }
            tick += 1;
        }
        let ticks = i64::try_from(tick - start).unwrap_or(i64::MAX);
        let faith = self.faith_per_tick().micros().saturating_mul(ticks);
        let faith = Amount::from_micros(faith).unwrap_or(Amount::MAX);
        self.state.run.faith = self.state.run.faith.saturating_add(faith);
        self.move_scouts(tick);
        self.state.run.tick = tick;
        self.state.run.stock = stock.minus(&cost);
        self.apply(action.clone());
        Ok(Waited::Bought)
    }

    /// Does the action like `dispatch`, but doesn't say what changed. For tools
    /// that play thousands of runs.
    #[cfg(feature = "dev")]
    pub fn dispatch_quickly(&mut self, action: &Action) -> Result<(), Reason> {
        let cost = self.check(action)?;
        let relics = self.relic_price(action);
        let gold = self.gold_price(action);
        self.state.run.stock = self.state.run.stock.minus(&cost);
        self.state.meta.relics = self.state.meta.relics.saturating_sub(relics);
        self.state.meta.gold = self.state.meta.gold.saturating_sub(gold);
        self.apply(action.clone());
        Ok(())
    }

    /// Lets time pass like `advance`, but doesn't say what changed.
    #[cfg(feature = "dev")]
    pub fn advance_quickly(&mut self, ticks: u32) {
        self.pass_time(ticks);
    }

    /// Income per second now, and what fits.
    #[cfg(feature = "dev")]
    pub fn income_and_cap(&self) -> (PerResource<Amount>, PerResource<Amount>) {
        let cap = self.cap();
        let income = after_soft_cap(&self.full_income(), &self.state.run.stock, &cap);
        (income.map(per_second), cap)
    }

    /// What setting sail would give now, whether or not it is allowed.
    #[cfg(feature = "dev")]
    pub fn worth(&self) -> u32 {
        let relics = self.relics();
        relics.without_faith().saturating_add(relics.from_faith)
    }

    /// The building on a tile and its level.
    #[cfg(feature = "dev")]
    pub fn building_on(&self, tile: Hex) -> Option<(&str, u16)> {
        let placed = self.state.run.buildings.get(&tile)?;
        Some((&placed.building, placed.level))
    }

    #[cfg(feature = "dev")]
    pub fn is_owned(&self, tile: Hex) -> bool {
        self.state.run.owned.contains(&tile)
    }

    /// Lets time pass, one tick at a time. A tick's income depends on the
    /// stock at its start.
    pub fn advance(&mut self, ticks: u32) -> Diff {
        let changed = self.pass_time(ticks);
        self.diff(changed)
    }

    /// Returns the tiles that scouts have changed.
    pub(crate) fn pass_time(&mut self, ticks: u32) -> Vec<Hex> {
        if self.state.run.ended {
            return Vec::new();
        }
        // Only actions change these. Nothing that scouts do matters to them.
        let income = self.full_income();
        let cap = self.cap();
        let market = self.market();
        for _ in 0..ticks {
            let stock = &self.state.run.stock;
            let received = after_soft_cap(&income, stock, &cap);
            self.state.run.stock = stock.plus(&received);
            self.state.run.total_produced = self.state.run.total_produced.plus(&received);
            if let Some(trade) = trade(&market, &received, &self.state.run.stock, &cap) {
                let left = self.state.run.stock.minus(&trade.sold);
                self.state.run.stock = left.plus(&trade.bought);
            }
        }
        let faith = self.faith_per_tick().micros().saturating_mul(ticks.into());
        let faith = Amount::from_micros(faith).unwrap_or(Amount::MAX);
        self.state.run.faith = self.state.run.faith.saturating_add(faith);
        let end = self.state.run.tick.saturating_add(u64::from(ticks));
        let changed = self.move_scouts(end);
        self.state.run.tick = end;
        changed
    }

    pub(crate) fn data(&self) -> &GameData {
        &self.data
    }

    /// What the upgrades from the shrine give together.
    pub fn bonuses(&self) -> &Bonuses {
        &self.bonuses
    }

    pub(crate) fn upgrade_level(&self, upgrade: &str) -> u16 {
        let level = self.state.meta.upgrades.get(upgrade);
        level.copied().unwrap_or(0)
    }

    fn set_upgrade(&mut self, upgrade: String, level: u16) {
        let upgrades = &mut self.state.meta.upgrades;
        if level == 0 {
            upgrades.remove(&upgrade);
        } else {
            upgrades.insert(upgrade, level);
        }
        self.bonuses = Bonuses::new(&self.data.upgrades, upgrades);
    }

    fn wins(&self, upgrade: &str) -> bool {
        let found = self.data.upgrades.get(upgrade);
        found.is_some_and(crate::Upgrade::wins)
    }

    /// What taking back all upgrades returns: what was really paid, apart from
    /// the price of what won the game.
    pub(crate) fn paid_for_upgrades(&self) -> Treasure {
        let meta = &self.state.meta;
        meta.spent.minus(meta.spent_to_win)
    }

    /// Whether a run can start on this map.
    pub(crate) fn check_map(&self, map: &str) -> Result<(), Reason> {
        if !self.data.maps.contains_key(map) {
            return Err(Reason::UnknownMap);
        }
        let mut upgrades = self.data.upgrades.iter();
        let chart = upgrades.find(|(_, u)| matches!(&u.effect, Effect::Map(id) if id == map));
        match chart {
            Some((id, _)) if self.upgrade_level(id) == 0 => Err(Reason::Locked {
                upgrade: id.clone(),
            }),
            _ => Ok(()),
        }
    }

    /// What has to be spent on others before this one can be bought, if that
    /// isn't done yet.
    pub(crate) fn left_to_spend(&self, upgrade: &crate::Upgrade) -> Option<Spending> {
        let (spent, needed) = (self.state.meta.spent.relics, upgrade.spend_first);
        (spent < needed).then_some(Spending { spent, needed })
    }

    /// Whether another level can be bought, apart from its price.
    pub(crate) fn check_upgrade(&self, id: &str) -> Result<(), Reason> {
        let upgrade = self.data.upgrades.get(id).ok_or(Reason::UnknownUpgrade)?;
        if usize::from(self.upgrade_level(id)) >= upgrade.costs.len() {
            return Err(Reason::MaxLevel);
        }
        let mut required = upgrade.requires.iter();
        match required.find(|id| self.upgrade_level(id) == 0) {
            Some(missing) => Err(Reason::Locked {
                upgrade: missing.clone(),
            }),
            None => match self.left_to_spend(upgrade) {
                Some(Spending { needed, .. }) => Err(Reason::TooFewSpent { needed }),
                None => Ok(()),
            },
        }
    }

    fn set_core_level(&mut self, level: u16) {
        self.state.run.core_level = level;
        let best = &mut self.state.meta.best_core_level;
        *best = (*best).max(level.into());
    }

    /// What there is, and what setting sail now would add.
    pub(crate) fn relics(&self) -> Relics {
        let mut from_churches: u32 = 0;
        for placed in self.state.run.buildings.values() {
            if self.data.buildings[&placed.building]
                .faith_per_second
                .is_some()
            {
                // Level n gives n relics on top of the levels before.
                let level = u32::from(placed.level);
                let relics = level * (level + 1) / 2;
                from_churches = from_churches
                    .saturating_add(relics)
                    .saturating_add(self.bonuses.relics_per_church);
            }
        }
        let claimed = self.state.run.claimed_ruins.iter();
        let from_ruins = claimed
            .filter_map(|tile| {
                Some(
                    self.ruins_at_start(*tile)?
                        .prize(tile.distance(Hex::CENTRE)),
                )
            })
            .map(|prize| prize.relics)
            .fold(0, u32::saturating_add);
        let mut from_faith = 0;
        let mut left = self.state.run.faith.micros();
        let mut next = None;
        for (relic, &needed) in self.data.tables.faith.iter().enumerate() {
            let needed = self.slower_faith(needed, relic);
            if left < needed {
                next = Some(needed);
                break;
            }
            left -= needed;
            from_faith += 1;
        }
        let rate = self.faith_per_tick();
        let waits = next.filter(|_| rate > Amount::ZERO && !self.state.run.ended);
        let ticks = |needed: i64| {
            let missing = (needed - left).unsigned_abs();
            missing.div_ceil(rate.micros().unsigned_abs())
        };
        Relics {
            owned: self.state.meta.relics,
            gold: self.state.meta.gold,
            needed: self.data.economy.sail.after(self.state.meta.sailed),
            from_churches,
            from_ruins,
            from_scouts: self.state.run.scouts.home,
            from_core: self.core().relics,
            churches: self.churches(),
            ruins: self.state.run.claimed_ruins.len(),
            from_faith,
            faith: self.state.run.faith,
            faith_per_second: per_second(rate),
            towards_next: Amount::from_micros(left).unwrap_or(Amount::MAX),
            next_needs: next.and_then(Amount::from_micros),
            next_in_ticks: waits.map(ticks),
        }
    }

    /// What the table says for the relic after this many, with the upgrades that
    /// make it grow more slowly.
    fn slower_faith(&self, needed: i64, relics: usize) -> i64 {
        let growth = self.data.costs.faith.growth;
        let needed = Amount::from_micros(needed).unwrap_or(Amount::MAX);
        one_grown_slower(needed, growth, self.bonuses.faith_growth, relics).micros()
    }

    fn churches(&self) -> usize {
        let placed = self.state.run.buildings.values();
        placed
            .filter(|p| self.data.buildings[&p.building].faith_per_second.is_some())
            .count()
    }

    fn faith_per_tick(&self) -> Amount {
        let placed = self.state.run.buildings.iter();
        placed
            .filter_map(|(&tile, p)| {
                let rate = self.data.buildings[&p.building].faith_per_second?;
                let faith = per_tick(rate, p.level, self.bonuses.faith);
                Some(percent_of(faith, 100 + self.ruins_add(tile, &p.building)))
            })
            .fold(Amount::ZERO, Amount::saturating_add)
    }

    /// How much better this building is for standing on claimed ruins, in
    /// percent. 0 for those that don't gain from it, such as a town hall.
    fn ruins_add(&self, tile: Hex, building: &str) -> u32 {
        let gains = self.data.buildings[building].gains_on_ruins();
        if gains && self.state.run.claimed_ruins.contains(&tile) {
            self.data.economy.ruins_bonus
        } else {
            0
        }
    }

    fn claim_price(&self, tile: Hex) -> Result<PerResource<Amount>, Reason> {
        if !self.is_revealed(tile) {
            return Err(Reason::Hidden);
        }
        if self.state.run.owned.contains(&tile) {
            return Err(Reason::AlreadyOwned);
        }
        if self.is_closed(tile) {
            return Err(Reason::Blocked);
        }
        if let Some(upgrade) = self.opened_by_upgrade(tile) {
            return Err(Reason::Locked { upgrade });
        }
        // Otherwise it only costs more.
        let has_limit = self.data.economy.distance_growth.is_none();
        if has_limit && self.steps_beyond(tile) > 0 {
            let core_level = self.core_level_reaching(tile.distance(Hex::CENTRE));
            return Err(Reason::TooFar { core_level });
        }
        if !self.is_next_to_yours(tile) {
            return Err(Reason::NotAdjacent);
        }
        if let Some(reason) = self.waits_for_free_claims(tile) {
            return Err(reason);
        }
        let cost = self.claim_cost_of(tile, 0);
        Ok(cost.expect("an unowned tile exists, and the data has a cost for every tile"))
    }

    /// Whether you can get there from land that you own, or over a bridge.
    fn is_next_to_yours(&self, tile: Hex) -> bool {
        let owned = &self.state.run.owned;
        let near = tile.neighbours();
        near.iter().any(|n| owned.contains(n) && self.leads_on(*n))
    }

    /// Whether the tiles next to this one of yours can be reached from it. Water
    /// leads nowhere without a bridge.
    fn leads_on(&self, tile: Hex) -> bool {
        let placed = self.state.run.buildings.get(&tile);
        !self.is_blocked(tile) || placed.is_some_and(|placed| self.is_bridge(&placed.building))
    }

    /// The land around watchtowers that is too far for the core alone.
    fn watched(&self) -> BTreeSet<Hex> {
        let reach = self.core().claim_distance;
        let mut found = BTreeSet::new();
        for (&tile, placed) in &self.state.run.buildings {
            let Some(tower) = &self.data.buildings[&placed.building].watchtower else {
                continue;
            };
            let mut seen = BTreeSet::from([tile]);
            for _ in 0..tower.near {
                let around: Vec<Hex> = seen.iter().flat_map(|hex| hex.neighbours()).collect();
                seen.extend(around);
            }
            let farthest = reach.saturating_add(tower.farther);
            let far = reach.saturating_add(1)..=farthest;
            found.extend(
                seen.into_iter()
                    .filter(|hex| far.contains(&hex.distance(Hex::CENTRE))),
            );
        }
        found
    }

    fn ruins_price(&self, tile: Hex) -> Result<PerResource<Amount>, Reason> {
        if !self.state.run.owned.contains(&tile) {
            return Err(Reason::NotOwned);
        }
        // The dev UI can build on ruins.
        if self.state.run.buildings.contains_key(&tile) {
            return Err(Reason::HasBuilding);
        }
        let ruins = self.ruins(tile).ok_or(Reason::NoRuins)?;
        Ok(ruins.cost.clone())
    }

    /// What can still be claimed on this tile of the map.
    pub(crate) fn ruins(&self, tile: Hex) -> Option<&RuinsPrize> {
        if self.state.run.claimed_ruins.contains(&tile) {
            return None;
        }
        let ruins = self.ruins_at_start(tile)?;
        Some(ruins.prize(tile.distance(Hex::CENTRE)))
    }

    pub(crate) fn ruins_at_start(&self, tile: Hex) -> Option<&Ruins> {
        self.data.terrain[&self.state.run.map[&tile]].ruins.as_ref()
    }

    /// What the tile is now. Ruins stay until they are claimed and scouts have
    /// nothing left to fetch either.
    pub(crate) fn terrain(&self, tile: Hex) -> &String {
        match self.ruins_at_start(tile) {
            Some(ruins)
                if self.state.run.claimed_ruins.contains(&tile) && !self.has_loose(tile) =>
            {
                &ruins.becomes
            }
            _ => &self.state.run.map[&tile],
        }
    }

    fn build_price(&self, tile: Hex, building: &str) -> Result<PerResource<Amount>, Reason> {
        if self.placed(tile)?.is_some() {
            return Err(Reason::HasBuilding);
        }
        self.fits(self.terrain(tile), building)?;
        let core_level = self.data.buildings[building].core_level;
        if self.state.run.core_level < core_level {
            return Err(Reason::CoreTooLow { core_level });
        }
        let mut placed = self.state.run.buildings.values();
        if self.is_unique(building) && placed.any(|p| p.building == building) {
            return Err(Reason::OnlyOne);
        }
        if self.is_bridge(building) && !self.leads_somewhere(tile) {
            return Err(Reason::NoOtherSide);
        }
        Ok(self.build_cost(building))
    }

    /// Whether there is land next to this water that you can't claim from
    /// where you are.
    fn leads_somewhere(&self, water: Hex) -> bool {
        let run = &self.state.run;
        let is_land = |tile: &Hex| run.map.contains_key(tile) && !self.is_blocked(*tile);
        let near = water.neighbours();
        near.iter()
            .any(|n| is_land(n) && !run.owned.contains(n) && !self.is_next_to_yours(*n))
    }

    fn upgrade_price(&self, tile: Hex) -> Result<PerResource<Amount>, Reason> {
        if tile == Hex::CENTRE {
            return self.core_upgrade_cost().ok_or(Reason::MaxLevel);
        }
        let placed = self.placed(tile)?.ok_or(Reason::NoBuilding)?;
        self.upgrade_cost(placed).ok_or(Reason::MaxLevel)
    }

    fn destroy_price(&self, tile: Hex) -> Result<PerResource<Amount>, Reason> {
        self.placed(tile)?.ok_or(Reason::NoBuilding)?;
        Ok(PerResource::default())
    }

    fn surrender_price(&self, tile: Hex) -> Result<PerResource<Amount>, Reason> {
        if self.placed(tile)?.is_some() {
            return Err(Reason::HasBuilding);
        }
        let run = &self.state.run;
        // Otherwise the land on the way to ruins would only be borrowed.
        if run.given.contains(&tile) || run.claimed_ruins.contains(&tile) {
            return Err(Reason::KeptForGood);
        }
        // Also as if there were bridges on all your water. Otherwise, whoever
        // destroys one could give back the way to what is on the other side.
        for all_water in [false, true] {
            let before = self.connected(None, all_water);
            let after = self.connected(Some(tile), all_water);
            if before.iter().any(|t| *t != tile && !after.contains(t)) {
                return Err(Reason::CutsOff);
            }
        }
        Ok(PerResource::default())
    }

    /// Your tiles that you can reach from the core over your own land and
    /// bridges, as if you didn't own `without`. With `all_water`, over all water
    /// of yours.
    fn connected(&self, without: Option<Hex>, all_water: bool) -> BTreeSet<Hex> {
        let run = &self.state.run;
        let mut found = BTreeSet::from([Hex::CENTRE]);
        let mut edge = vec![Hex::CENTRE];
        while let Some(tile) = edge.pop() {
            if !all_water && !self.leads_on(tile) {
                continue;
            }
            for next in tile.neighbours() {
                if run.owned.contains(&next) && Some(next) != without && found.insert(next) {
                    edge.push(next);
                }
            }
        }
        found
    }

    /// The building on an owned tile, if any.
    fn placed(&self, tile: Hex) -> Result<Option<&Placed>, Reason> {
        if let Some(placed) = self.state.run.buildings.get(&tile) {
            return Ok(Some(placed));
        }
        if !self.state.run.owned.contains(&tile) {
            return Err(Reason::NotOwned);
        }
        if tile == Hex::CENTRE {
            return Err(Reason::IsCore);
        }
        Ok(None)
    }

    /// `None` at the highest level.
    fn upgrade_cost(&self, placed: &Placed) -> Option<PerResource<Amount>> {
        self.level_cost(&placed.building, placed.level)
    }

    /// Of all levels up to this one together. `None` if there are none, or no
    /// such level.
    fn cost_up_to(&self, placed: &Placed, level: u16) -> Option<PerResource<Amount>> {
        let steps = (placed.level..level).map(|level| {
            let building = placed.building.clone();
            self.upgrade_cost(&Placed { building, level })
        });
        steps.reduce(|sum, next| Some(sum?.plus(&next?)))?
    }

    /// The land that has its normal price only once the core has its next level.
    pub fn next_level_reaches(&self) -> Vec<Hex> {
        let mut next = self.without_history();
        next.state.run.core_level = next.state.run.core_level.saturating_add(1);
        if usize::from(next.state.run.core_level) > self.data.economy.core_levels.len() {
            return Vec::new();
        }
        let tiles = self.state.run.map.keys().copied();
        tiles
            .filter(|tile| {
                self.is_revealed(*tile)
                    && !self.is_owned_tile(*tile)
                    && self.steps_beyond(*tile) > 0
                    && next.steps_beyond(*tile) == 0
            })
            .collect()
    }

    /// The highest level of a building that you can pay for now, which is the
    /// one it has if you can't pay for any.
    pub fn affordable_level(&self, tile: Hex) -> Option<u16> {
        let placed = self.state.run.buildings.get(&tile)?;
        let mut left = self.state.run.stock.clone();
        let mut placed = placed.clone();
        while let Some(cost) = self.upgrade_cost(&placed)
            && left.missing(&cost).is_none()
        {
            left = left.minus(&cost);
            placed.level += 1;
        }
        Some(placed.level)
    }

    /// What the core does at its current level.
    pub(crate) fn core(&self) -> &CoreLevel {
        &self.data.economy.core_levels[usize::from(self.state.run.core_level) - 1]
    }

    /// `None` at the highest level.
    fn core_upgrade_cost(&self) -> Option<PerResource<Amount>> {
        let levels = &self.data.economy.core_levels;
        let next = levels.get(usize::from(self.state.run.core_level))?;
        Some(less(&next.cost, self.bonuses.core_discount))
    }

    /// The buildings that need exactly this level of the core.
    fn opened_by(&self, core_level: u16) -> Vec<String> {
        let buildings = self.data.buildings.iter();
        let opened = buildings.filter(|(_, building)| building.core_level == core_level);
        opened.map(|(id, _)| id.clone()).collect()
    }

    /// The lowest level at which land this far away can be claimed. A run on an
    /// older, larger map may have land that no level reaches.
    fn core_level_reaching(&self, distance: u32) -> u16 {
        let levels = (1..).zip(&self.data.economy.core_levels);
        let mut reaching = levels.filter(|(_, level)| level.claim_distance >= distance);
        reaching.next().map_or(u16::MAX, |(level, _)| level)
    }

    /// Whether each part of a price fits in the stores as they are now.
    pub fn room_for(&self, cost: &PerResource<Amount>) -> PerResource<Room> {
        let room = cost.zip(&self.cap(), |cost, cap| {
            if cost <= cap {
                Room::Fits
            } else if cost < income_stops_at(cap) {
                Room::Slowly
            } else {
                Room::Never
            }
        });
        let missing = cost.minus(&self.state.run.stock);
        missing.zip(&room, |missing, room| match missing {
            Amount::ZERO => Room::Fits,
            _ => room,
        })
    }

    /// How much of each resource fits before the soft cap sets in, rounded
    /// down to a whole number of units.
    pub(crate) fn cap(&self) -> PerResource<Amount> {
        let base = self.data.economy.base_cap;
        let mut cap = PerResource::default().map(|_| base);
        let placed = self.state.run.buildings.iter().map(|(&tile, placed)| {
            let better = 100 + self.ruins_add(tile, &placed.building);
            (&placed.building, placed.level, better)
        });
        let core = self.core_as_warehouse();
        let core = core.map(|(building, level)| (building, level, 100));
        for (building, level, better) in placed.chain(core) {
            if let Some(table) = &self.data.tables.buildings[building].capacity {
                let only_stores = self.data.buildings[building].produces_per_second.is_none();
                let bonus = if only_stores { self.bonuses.storage } else { 0 };
                let percent = bonus.saturating_add(100);
                let levels = 0..usize::from(level);
                for added in levels.filter_map(|level| table.entry(level)) {
                    let room = |amount| percent_of(percent_of(amount, percent), better);
                    cap = cap.plus(&added.map(room));
                }
            }
        }
        cap.map(Amount::whole_units)
    }

    /// The building that an upgrade makes the core count as, for its room, and
    /// the level of it.
    fn core_as_warehouse(&self) -> Option<(&String, u16)> {
        let building = self.bonuses.core_warehouse.as_ref()?;
        let more = self.bonuses.core_warehouse_levels;
        let level = self.core().warehouse_level;
        let level = level.unwrap_or(self.state.run.core_level);
        Some((building, level.saturating_add(more)))
    }

    /// Income per tick before the soft cap.
    fn full_income(&self) -> PerResource<Amount> {
        let core = &self.data.economy.core_income_per_second;
        let mut income = core.map(|rate| per_tick(rate, 1, 0));
        for (&tile, placed) in &self.state.run.buildings {
            if let Some(rates) = &self.data.buildings[&placed.building].produces_per_second {
                let boost = self.boost(tile, &placed.building);
                let ground = &self.data.terrain[self.terrain(tile)].income;
                let better = 100 + self.ruins_add(tile, &placed.building);
                let made = rates.zip(ground, |rate, more| {
                    let rate = self.data.economy.made_at(rate, placed.level);
                    let made = per_tick(rate, 1, boost);
                    percent_of(percent_of(made, more.saturating_add(100)), better)
                });
                income = income.plus(&made);
            }
        }
        let halls = self.state.run.buildings.iter();
        let halls = halls.fold(0, |sum: u32, (&tile, placed)| {
            sum.saturating_add(self.town_hall_adds(tile, placed))
        });
        let all = halls.saturating_add(100 + self.core().income);
        income.zip(&self.bonuses.income, |amount, bonus| {
            percent_of(amount, bonus.saturating_add(all))
        })
    }

    /// What this building adds to all income, in percent. 0 unless it is a town
    /// hall.
    fn town_hall_adds(&self, tile: Hex, placed: &Placed) -> u32 {
        let Some(hall) = &self.data.buildings[&placed.building].town_hall else {
            return 0;
        };
        let neighbours = tile.neighbours();
        let near = neighbours.iter();
        let types: BTreeSet<&String> = near
            .filter_map(|n| Some(&self.state.run.buildings.get(n)?.building))
            .collect();
        let types = u32::try_from(types.len()).unwrap_or(0);
        types
            .saturating_mul(hall.percent.into())
            .saturating_mul(placed.level.into())
    }

    #[cfg(feature = "dev")]
    pub(crate) fn has_market(&self) -> bool {
        self.market().percent > 0
    }

    fn market(&self) -> Market {
        let mut market = Market::default();
        for placed in self.state.run.buildings.values() {
            if let Some(trades) = &self.data.buildings[&placed.building].trades {
                let more = u32::from(trades.percent).saturating_mul(placed.level.into());
                market.percent = market.percent.saturating_add(more).min(100);
                let returns = u32::from(trades.returns).saturating_add(self.bonuses.trade);
                // Never the same as what was sold.
                market.returns = market.returns.max(returns.min(95));
            }
        }
        market
    }

    /// Percent that the neighbours add to the income of `building` on `tile`.
    fn boost(&self, tile: Hex, building: &str) -> u32 {
        let neighbours = tile.neighbours();
        let placed = neighbours
            .iter()
            .filter_map(|&n| Some((n, self.state.run.buildings.get(&n)?)));
        placed
            .filter_map(|(at, p)| {
                let boost = self.data.buildings[&p.building].boosts.as_ref()?;
                let reaches = boost.buildings.iter().any(|target| target == building);
                reaches.then(|| self.gives(at, &p.building, p.level))?
            })
            .sum()
    }

    /// Percent that `building` on `tile` adds to the income of those next to
    /// it that it boosts. `None` if it boosts nothing.
    fn gives(&self, tile: Hex, building: &str, level: u16) -> Option<u32> {
        let boost = self.data.buildings[building].boosts.as_ref()?;
        let more = self.bonuses.boost.get(building).copied().unwrap_or(0);
        let percent = u32::from(boost.percent).saturating_add(more);
        let all = percent.saturating_mul(level.into());
        let better = 100 + self.ruins_add(tile, building);
        // Rounding last, so that small percentages gain something too.
        Some(all.saturating_mul(better) / 100)
    }

    /// The tiles that a building on `tile` can affect.
    fn with_neighbours(&self, tile: Hex) -> Vec<Hex> {
        let near = tile.neighbours().into_iter();
        near.filter(|n| self.state.run.owned.contains(n))
            .chain([tile])
            .collect()
    }

    /// Water that nothing can be built on, so there is no point in owning it.
    fn is_closed(&self, tile: Hex) -> bool {
        let terrain = &self.state.run.map[&tile];
        let mut buildings = self.data.buildings.values();
        self.is_blocked(tile) && !buildings.any(|b| b.on_water() && b.terrain.contains(terrain))
    }

    /// The upgrade without which there is nothing to do with this tile, because
    /// it isn't land and everything that stands on it is locked.
    fn opened_by_upgrade(&self, tile: Hex) -> Option<String> {
        if !self.is_blocked(tile) {
            return None;
        }
        let terrain = &self.state.run.map[&tile];
        let mut needed = None;
        for (id, building) in &self.data.buildings {
            if !building.on_water() {
                continue;
            }
            match self.fits(terrain, id) {
                Ok(()) => return None,
                Err(Reason::Locked { upgrade }) => needed = Some(upgrade),
                Err(_) => {}
            }
        }
        needed
    }

    /// Not land.
    pub(crate) fn is_blocked(&self, tile: Hex) -> bool {
        self.data.terrain[&self.state.run.map[&tile]].blocked
    }

    pub(crate) fn is_owned_tile(&self, tile: Hex) -> bool {
        self.state.run.owned.contains(&tile)
    }

    pub(crate) fn has_bridge(&self, tile: Hex) -> bool {
        let placed = self.state.run.buildings.get(&tile);
        placed.is_some_and(|placed| self.is_bridge(&placed.building))
    }

    pub(crate) fn is_revealed(&self, tile: Hex) -> bool {
        self.state
            .meta
            .revealed
            .get(&self.state.run.map_id)
            .is_some_and(|tiles| tiles.contains(&tile))
    }

    pub(crate) fn sight(&self) -> u32 {
        self.data.economy.sight.saturating_add(self.bonuses.sight)
    }

    /// Owns a tile and reveals the tiles around it. Returns every tile that changed.
    fn take(&mut self, tile: Hex) -> Vec<Hex> {
        self.state.run.owned.insert(tile);
        let mut changed = self.reveal_around(tile);
        changed.push(tile);
        changed
    }

    /// Returns the tiles that weren't visible before.
    fn reveal_around(&mut self, tile: Hex) -> Vec<Hex> {
        self.reveal_within(tile, self.sight())
    }

    pub(crate) fn reveal_within(&mut self, tile: Hex, sight: u32) -> Vec<Hex> {
        let revealed = self
            .state
            .meta
            .revealed
            .entry(self.state.run.map_id.clone())
            .or_default();
        let mut changed = Vec::new();
        let near = self.state.run.map.keys();
        for &next in near.filter(|next| tile.distance(**next) <= sight) {
            if revealed.insert(next) {
                changed.push(next);
            }
        }
        changed
    }

    fn diff(&self, changed: impl IntoIterator<Item = Hex>) -> Diff {
        let cap = self.cap();
        let full = self.full_income();
        let income = after_soft_cap(&full, &self.state.run.stock, &cap);
        let buildings = self.data.buildings.keys();
        Diff {
            tick: self.state.run.tick,
            stock: self.state.run.stock.clone(),
            trade: trade(&self.market(), &income, &self.state.run.stock, &cap).map(|trade| Trade {
                sold: trade.sold.map(per_second),
                bought: trade.bought.map(per_second),
            }),
            cap,
            income_per_second: income.map(per_second),
            full_income_per_second: full.map(per_second),
            relics: self.relics(),
            core: CoreView {
                level: self.state.run.core_level,
                max_level: self.data.economy.core_levels.len(),
                claim_distance: self.core().claim_distance,
                upgrade_cost: self.core_upgrade_cost(),
                opens: self.opened_by(self.state.run.core_level.saturating_add(1)),
            },
            ended: self.state.run.ended,
            claim_cost: self.claim_cost(),
            build_costs: buildings
                .map(|id| (id.clone(), self.build_cost(id)))
                .collect(),
            watched: self.watched(),
            scouts: self.scouts_view(),
            tiles: self.tile_views(changed),
        }
    }

    fn tile_views(&self, tiles: impl IntoIterator<Item = Hex>) -> BTreeMap<Hex, TileView> {
        tiles
            .into_iter()
            .map(|tile| {
                let placed = self.state.run.buildings.get(&tile);
                let view = TileView {
                    terrain: self.terrain(tile).clone(),
                    owned: self.state.run.owned.contains(&tile),
                    building: placed.map(|placed| BuildingView {
                        building: placed.building.clone(),
                        level: placed.level,
                        boost: self.boost(tile, &placed.building),
                        adds: self.town_hall_adds(tile, placed),
                        on_ruins: self.ruins_add(tile, &placed.building),
                        upgrade_cost: self.upgrade_cost(placed),
                    }),
                    loose: self.loose(tile),
                    claimed: self.state.run.claimed_ruins.contains(&tile),
                    shore: shore(&self.data.terrain, &self.state.run.map, tile),
                };
                (tile, view)
            })
            .collect()
    }
}

/// All markets together.
#[derive(Clone, Copy, Debug, Default)]
struct Market {
    /// Of the income of what is sold.
    percent: u32,
    /// Of what is sold.
    returns: u32,
}

/// What all markets do, per tick or per second.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Trade {
    pub sold: PerResource<Amount>,
    pub bought: PerResource<Amount>,
}

/// Sells a share of the income of everything above its cap, and splits what
/// that gives evenly over everything below its cap. `None` if there is nothing
/// to sell, or nothing that needs it.
///
/// Never sells more than comes in, so that no stock ever falls by waiting.
fn trade(
    market: &Market,
    income: &PerResource<Amount>,
    stock: &PerResource<Amount>,
    cap: &PerResource<Amount>,
) -> Option<Trade> {
    if market.percent == 0 {
        return None;
    }
    // Gold is only for the shrine, so nobody trades it.
    let mut above = stock.minus(cap);
    above.gold = Amount::ZERO;
    let sold = income.zip(&above, |income, above| {
        percent_of(income, market.percent).min(above)
    });
    let sum = sold.each().into_iter();
    let sum = sum.fold(Amount::ZERO, |sum, (_, sold)| sum.saturating_add(*sold));
    let mut short = stock.zip(cap, |stock, cap| stock < cap);
    short.gold = false;
    let buyers = short.each().into_iter().filter(|(_, short)| **short);
    let buyers = i64::try_from(buyers.count()).ok()?;
    let each = percent_of(sum, market.returns)
        .micros()
        .checked_div(buyers)?;
    let each = Amount::from_micros(each).filter(|each| *each > Amount::ZERO)?;
    let bought = short.zip(&short, |short, _| if short { each } else { Amount::ZERO });
    Some(Trade { sold, bought })
}

/// Each resource has its own cap.
fn after_soft_cap(
    income: &PerResource<Amount>,
    stock: &PerResource<Amount>,
    cap: &PerResource<Amount>,
) -> PerResource<Amount> {
    PerResource {
        timber: soft_cap(income.timber, stock.timber, cap.timber),
        stone: soft_cap(income.stone, stock.stone, cap.stone),
        metal: soft_cap(income.metal, stock.metal, cap.metal),
        food: soft_cap(income.food, stock.food, cap.food),
        gold: soft_cap(income.gold, stock.gold, cap.gold),
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::DataFiles;

    const EAST: Hex = Hex { q: 1, r: 0 };
    const SOUTH: Hex = Hex { q: -1, r: 1 };
    const FAR_EAST: Hex = Hex { q: 2, r: 0 };

    fn same(amount: i64) -> PerResource<Amount> {
        let amount = units(amount, 0).timber;
        PerResource::default().map(|_| amount)
    }

    fn units(timber: i64, stone: i64) -> PerResource<Amount> {
        let amount = |units| Amount::from_micros(units * Amount::UNIT).unwrap();
        PerResource {
            timber: amount(timber),
            stone: amount(stone),
            ..PerResource::default()
        }
    }

    /// The frozen copy, so that balance changes don't break the tests.
    pub(crate) const TEST_FILES: DataFiles = DataFiles {
        economy: include_str!("../tests/golden/data/economy.toml"),
        terrain: include_str!("../tests/golden/data/terrain.toml"),
        buildings: include_str!("../tests/golden/data/buildings.toml"),
        maps: include_str!("../tests/golden/data/maps.toml"),
        upgrades: include_str!("../tests/golden/data/upgrades.toml"),
        costs: include_str!("../tests/golden/data/costs.toml"),
        tables: include_str!("../tests/golden/data/tables.toml"),
    };

    pub(crate) fn test_data() -> GameData {
        GameData::parse(TEST_FILES).unwrap()
    }

    /// A real run on the first map, with every kind of action except destroy.
    pub(crate) fn played() -> Game {
        let mut game = Game::new(test_data(), "first", 1).unwrap();
        // The northeastern neighbour of the core is always forest.
        let tile = Hex { q: 1, r: -1 };
        game.advance(600);
        for action in [
            Action::Claim { tile },
            build(tile, "lumberjack"),
            Action::Upgrade { tile },
            Action::Claim { tile: EAST },
        ] {
            game.dispatch(action).unwrap();
            game.advance(777);
        }
        game
    }

    /// The 20-tile test map, made of plains only.
    fn game(stock: PerResource<Amount>) -> Game {
        let mut data = test_data();
        data.maps.get_mut("test").unwrap().mix = BTreeMap::from([("plains".to_owned(), 1)]);
        let mut game = Game::new(data, "test", 1).unwrap();
        game.state.run.stock = stock;
        game
    }

    #[track_caller]
    fn assert_rejected(game: &mut Game, tile: Hex, reason: Reason) {
        assert_rejected_action(game, Action::Claim { tile }, reason);
    }

    fn assert_rejected_action(game: &mut Game, action: Action, reason: Reason) {
        let before = game.state.clone();
        assert_eq!(game.dispatch(action), Err(reason));
        assert_eq!(game.state.clone(), before);
    }

    #[test]
    fn starts_with_the_core_and_its_neighbours() {
        let mut fresh = game(units(0, 0));
        fresh = Game::new(fresh.data, "test", 1).unwrap();
        assert_eq!(*fresh.stock(), units(30, 15));
        let tiles = fresh.tiles();
        assert_eq!(tiles.len(), 7);
        let owned: Vec<_> = tiles.iter().filter(|(_, t)| t.owned).collect();
        assert_eq!(owned.len(), 1);
        assert_eq!(*owned[0].0, Hex::CENTRE);
    }

    #[test]
    fn sight_reveals_more_but_only_neighbours_can_be_claimed() {
        let mut data = test_data();
        data.economy.sight = 2;
        let mut game = Game::new(data, "first", 1).unwrap();
        assert_eq!(game.tiles().len(), 19);
        game.state.run.stock = units(1000, 1000);
        assert_rejected(&mut game, FAR_EAST, Reason::NotAdjacent);
        // Five tiles at distance 2 from the new land weren't visible yet.
        let diff = game.dispatch(Action::Claim { tile: EAST }).unwrap();
        assert_eq!(diff.tiles.len(), 1 + 5);
    }

    #[test]
    fn water_knows_its_shore_before_the_land_is_seen() {
        let mut data = test_data();
        data.economy.sight = 1;
        data.terrain.get_mut("water").unwrap().water = true;
        data.maps.get_mut("test").unwrap().mix = BTreeMap::from([("plains".to_owned(), 1)]);
        let mut game = Game::new(data, "test", 1).unwrap();
        // East of the core, with more water in the southeast of it.
        let more = Hex { q: 1, r: 1 };
        for tile in [EAST, more] {
            game.state.run.map.insert(tile, "water".to_owned());
        }
        let tiles = game.tiles();
        assert!(!tiles.contains_key(&FAR_EAST));
        assert!(!tiles.contains_key(&more));
        assert_eq!(tiles[&EAST].shore, Some(vec![0, 2, 3, 4, 5]));
        assert_eq!(tiles[&Hex::CENTRE].shore, None);
        // What is beyond the edge of the map isn't land.
        game.state.run.map.remove(&FAR_EAST);
        assert_eq!(game.tiles()[&EAST].shore, Some(vec![2, 3, 4, 5]));
    }

    #[test]
    fn unknown_map_is_an_error() {
        let data = GameData::clone(&game(units(0, 0)).data);
        let error = Game::new(data, "nowhere", 1).unwrap_err();
        assert_eq!(error, UnknownMap("nowhere".to_owned()));
    }

    #[test]
    fn claiming_pays_reveals_and_raises_the_cost() {
        let mut game = game(units(100, 50));
        let before = game.tiles();
        let diff = game.dispatch(Action::Claim { tile: EAST }).unwrap();

        assert_eq!(diff.stock, units(60, 30));
        assert_eq!(*game.stock(), diff.stock);
        let next = diff.claim_cost.unwrap();
        assert_eq!(next.timber.micros(), 50_400_000);
        assert_eq!(next.stone.micros(), 25_200_000);

        // The claimed tile and its three neighbours in ring 2.
        assert_eq!(diff.tiles.len(), 4);
        assert!(diff.tiles[&EAST].owned);
        assert!(!diff.tiles[&FAR_EAST].owned);

        // Applying the diff to the old view gives the new view.
        let mut patched = before;
        patched.extend(diff.tiles);
        assert_eq!(patched, game.tiles());
    }

    #[test]
    fn the_exact_cost_is_enough() {
        let mut game = game(units(40, 20));
        let diff = game.dispatch(Action::Claim { tile: EAST }).unwrap();
        assert_eq!(diff.stock, units(0, 0));
    }

    #[test]
    fn rejects_hidden_tiles() {
        let mut game = game(units(1000, 1000));
        assert!(game.state.run.map.contains_key(&FAR_EAST));
        assert_rejected(&mut game, FAR_EAST, Reason::Hidden);
        assert_rejected(&mut game, Hex { q: 99, r: 0 }, Reason::Hidden);
    }

    #[test]
    fn rejects_owned_tiles() {
        let mut game = game(units(1000, 1000));
        assert_rejected(&mut game, Hex::CENTRE, Reason::AlreadyOwned);
        game.dispatch(Action::Claim { tile: EAST }).unwrap();
        assert_rejected(&mut game, EAST, Reason::AlreadyOwned);
    }

    /// Happens when a tile was revealed in an earlier run.
    #[test]
    fn rejects_tiles_that_are_not_adjacent() {
        let mut game = game(units(1000, 1000));
        game.state
            .meta
            .revealed
            .get_mut("test")
            .unwrap()
            .insert(FAR_EAST);
        assert_rejected(&mut game, FAR_EAST, Reason::NotAdjacent);
    }

    #[test]
    fn rejects_blocked_terrain() {
        let mut game = game(units(1000, 1000));
        game.state.run.map.insert(EAST, "water".to_owned());
        assert_rejected(&mut game, EAST, Reason::Blocked);
    }

    #[test]
    fn no_claim_cost_when_only_water_is_left() {
        let mut game = game(units(0, 0));
        assert!(game.claim_cost().is_some());
        for (tile, terrain) in game.state.run.map.iter_mut() {
            if *tile != Hex::CENTRE {
                *terrain = "water".to_owned();
            }
        }
        assert_eq!(game.claim_cost(), None);
    }

    #[test]
    fn rejects_what_you_cannot_afford() {
        for (stock, missing) in [
            (units(39, 20), units(1, 0)),
            (units(40, 19), units(0, 1)),
            (units(0, 0), units(40, 20)),
        ] {
            let mut game = game(stock);
            assert_rejected(&mut game, EAST, Reason::CannotAfford { missing });
        }
    }

    #[test]
    fn the_whole_map_can_be_claimed() {
        let mut game = game(units(1_000_000, 1_000_000));
        for _ in 1..20 {
            assert!(game.claim_cost().is_some());
            let tile = game
                .tiles()
                .into_keys()
                .find(|&t| game.check(&Action::Claim { tile: t }).is_ok())
                .expect("a tile can be claimed");
            game.dispatch(Action::Claim { tile }).unwrap();
        }
        assert_eq!(game.state.run.owned.len(), 20);
        assert_eq!(game.claim_cost(), None);
    }

    const WEST: Hex = Hex { q: -1, r: 0 };
    const SOUTH_EAST: Hex = Hex { q: 0, r: 1 };

    fn build(tile: Hex, building: &str) -> Action {
        let building = building.to_owned();
        Action::Build { tile, building }
    }

    fn micros(timber: i64, stone: i64, metal: i64) -> PerResource<Amount> {
        PerResource {
            timber,
            stone,
            metal,
            food: 0,
            gold: 0,
        }
        .map_micros()
    }

    /// The cap with a warehouse, which has no room for food and gold in these tests.
    fn stored(amount: i64) -> PerResource<Amount> {
        PerResource {
            food: same(100).food,
            gold: same(100).gold,
            ..same(amount)
        }
    }

    /// Nothing raises the cap for food and gold in these tests.
    fn caps(timber: i64, stone: i64, metal: i64) -> PerResource<Amount> {
        PerResource {
            timber,
            stone,
            metal,
            food: 100_000_000,
            gold: 100_000_000,
        }
        .map_micros()
    }

    impl PerResource<i64> {
        fn map_micros(self) -> PerResource<Amount> {
            PerResource {
                timber: Amount::from_micros(self.timber).unwrap(),
                stone: Amount::from_micros(self.stone).unwrap(),
                metal: Amount::from_micros(self.metal).unwrap(),
                food: Amount::from_micros(self.food).unwrap(),
                gold: Amount::from_micros(self.gold).unwrap(),
            }
        }
    }

    /// Owns every tile. East is forest, west is plains, southeast is hills.
    fn settled() -> Game {
        let mut game = game(units(0, 0));
        let tiles: Vec<Hex> = game.state.run.map.keys().copied().collect();
        for tile in tiles {
            game.take(tile);
        }
        game.state.run.map.insert(EAST, "forest".to_owned());
        game.state.run.map.insert(SOUTH_EAST, "hills".to_owned());
        game.set_upgrade("lumber_mill".to_owned(), 1);
        game.set_upgrade("smelter".to_owned(), 1);
        rich(&mut game);
        game
    }

    fn rich(game: &mut Game) {
        game.state.run.stock = micros(1_000_000_000_000, 1_000_000_000_000, 1_000_000_000_000);
    }

    #[track_caller]
    fn assert_refused(game: &mut Game, action: Action, reason: Reason) {
        let before = game.state.clone();
        assert_eq!(game.dispatch(action), Err(reason));
        assert_eq!(game.state.clone(), before);
    }

    #[test]
    fn building_pays_and_produces() {
        let mut game = settled();
        game.state.run.stock = units(15, 5);
        let diff = game.dispatch(build(EAST, "lumberjack")).unwrap();
        assert_eq!(diff.stock, units(0, 0));
        // Core 1.0 and lumberjack 1.0; core 0.5.
        assert_eq!(diff.income_per_second, micros(2_000_000, 500_000, 0));
        assert_eq!(
            diff.build_costs["lumberjack"],
            micros(17_250_000, 5_750_000, 0)
        );
        assert_eq!(diff.build_costs["quarry"], units(10, 12));
        let view = diff.tiles[&EAST].building.as_ref().unwrap();
        assert_eq!((view.level, view.boost), (1, 0));
        assert_eq!(view.upgrade_cost, Some(micros(21_750_000, 7_250_000, 0)));

        let diff = game.advance(100);
        assert_eq!(diff.tick, 100);
        assert_eq!(diff.stock, units(20, 5));
        assert_eq!(*game.total_produced(), units(20, 5));
    }

    #[test]
    fn upgrades_add_a_level_of_income() {
        let mut game = settled();
        game.dispatch(build(EAST, "lumberjack")).unwrap();
        game.state.run.stock = micros(21_750_000, 7_250_000, 0);
        let diff = game.dispatch(Action::Upgrade { tile: EAST }).unwrap();
        assert_eq!(diff.stock, units(0, 0));
        assert_eq!(diff.income_per_second.timber.micros(), 3_000_000);
    }

    #[test]
    fn warehouses_raise_the_cap_and_later_cost_metal() {
        let mut game = settled();
        assert_eq!(game.view().cap, same(100));
        let diff = game.dispatch(build(WEST, "warehouse")).unwrap();
        assert_eq!(diff.cap, stored(180));
        let diff = game.dispatch(Action::Upgrade { tile: WEST }).unwrap();
        assert_eq!(diff.cap, stored(296));
        let next = diff.tiles[&WEST].building.clone().unwrap().upgrade_cost;
        assert_eq!(next, Some(micros(37_845_000, 25_230_000, 10_000_000)));
        // 296 + 168.2, rounded down.
        let diff = game.dispatch(Action::Upgrade { tile: WEST }).unwrap();
        assert_eq!(diff.cap, stored(464));
    }

    #[test]
    fn production_buildings_store_only_what_they_make() {
        let mut game = settled();
        let tables = &mut Arc::make_mut(&mut game.data).tables.buildings;
        tables.get_mut("lumberjack").unwrap().capacity = Some(PerResource {
            timber: vec![8_000_000, 11_600_000],
            stone: vec![0, 0],
            metal: vec![0, 0],
            food: vec![0, 0],
            gold: vec![0, 0],
        });
        let diff = game.dispatch(build(EAST, "lumberjack")).unwrap();
        assert_eq!(diff.cap, caps(108_000_000, 100_000_000, 100_000_000));
        // 100 + 8 + 11.6, rounded down.
        let diff = game.dispatch(Action::Upgrade { tile: EAST }).unwrap();
        assert_eq!(diff.cap, caps(119_000_000, 100_000_000, 100_000_000));

        // Timber is at its cap. The same amount of stone is over its own:
        // 0.5 × ((300 - 119) / 200)².
        game.state.run.stock = units(119, 119);
        let income = game.view().income_per_second;
        assert_eq!(income.timber, micros(3_000_000, 0, 0).timber);
        assert_eq!(income.stone, micros(0, 409_510, 0).stone);
    }

    #[test]
    fn boosts_reach_neighbours_of_the_right_type_only() {
        let mut game = settled();
        // North of the core's eastern neighbour, so next to both.
        let mill = Hex { q: 1, r: -1 };
        game.dispatch(build(EAST, "lumberjack")).unwrap();
        game.dispatch(build(SOUTH_EAST, "quarry")).unwrap();
        game.dispatch(build(mill, "lumber_mill")).unwrap();
        let diff = game.dispatch(Action::Upgrade { tile: mill }).unwrap();
        assert_eq!(diff.tiles[&EAST].building.as_ref().unwrap().boost, 50);
        game.state.run.stock = units(0, 0);
        // Core 1.0 and 1.0 × 150%; core 0.5 and quarry 0.7 unboosted.
        let income = game.view().income_per_second;
        assert_eq!(income, micros(2_500_000, 1_200_000, 0));

        // Too far away.
        let mut game = settled();
        game.dispatch(build(EAST, "lumberjack")).unwrap();
        game.dispatch(build(WEST, "lumber_mill")).unwrap();
        assert_eq!(game.tiles()[&EAST].building.as_ref().unwrap().boost, 0);
    }

    #[test]
    fn destroying_is_free_and_refunds_nothing() {
        let mut game = settled();
        game.dispatch(build(WEST, "warehouse")).unwrap();
        game.state.run.stock = units(3, 2);
        let diff = game.dispatch(Action::Destroy { tile: WEST }).unwrap();
        assert_eq!(diff.stock, units(3, 2));
        assert_eq!(diff.cap, same(100));
        assert_eq!(diff.build_costs["warehouse"], units(18, 12));
        assert_eq!(diff.tiles[&WEST].building, None);
        assert!(diff.tiles[&WEST].owned);
    }

    #[test]
    fn says_why_building_is_not_possible() {
        let mut game = settled();
        game.state.run.owned.remove(&FAR_EAST);
        assert_refused(&mut game, build(FAR_EAST, "warehouse"), Reason::NotOwned);
        assert_refused(&mut game, build(Hex::CENTRE, "warehouse"), Reason::IsCore);
        assert_refused(&mut game, build(EAST, "casino"), Reason::UnknownBuilding);
        assert_refused(&mut game, build(EAST, "warehouse"), Reason::WrongTerrain);
        assert_refused(
            &mut game,
            Action::Upgrade { tile: EAST },
            Reason::NoBuilding,
        );
        let destroy = |tile| Action::Destroy { tile };
        assert_refused(&mut game, destroy(EAST), Reason::NoBuilding);
        assert_refused(&mut game, destroy(Hex::CENTRE), Reason::IsCore);
        assert_refused(&mut game, destroy(FAR_EAST), Reason::NotOwned);

        game.dispatch(build(EAST, "lumberjack")).unwrap();
        assert_refused(&mut game, build(EAST, "lumber_mill"), Reason::HasBuilding);

        game.state.run.stock = units(0, 0);
        let missing = micros(21_750_000, 7_250_000, 0);
        let reason = Reason::CannotAfford { missing };
        assert_refused(&mut game, Action::Upgrade { tile: EAST }, reason);
        game.state.run.buildings.get_mut(&EAST).unwrap().level = 40;
        assert_refused(&mut game, Action::Upgrade { tile: EAST }, Reason::MaxLevel);
    }

    #[test]
    fn diffs_add_up_to_the_whole_view() {
        let mut game = settled();
        let mut tiles = game.view().tiles;
        let mill = Hex { q: 1, r: -1 };
        for action in [
            build(EAST, "lumberjack"),
            build(mill, "lumber_mill"),
            Action::Upgrade { tile: mill },
            Action::Destroy { tile: mill },
            build(mill, "warehouse"),
        ] {
            let diff = game.dispatch(action).unwrap();
            tiles.extend(diff.tiles.clone());
            assert_eq!(
                Diff {
                    tiles: tiles.clone(),
                    ..diff
                },
                game.view()
            );
        }
    }

    #[test]
    fn a_tick_uses_the_stock_at_its_start() {
        let mut game = game(units(0, 0));
        // 0.1 below the cap: a full tick of 0.1, then one at exactly the cap,
        // then one at 100.1: 0.1 × (199.9 / 200)².
        game.state.run.stock.timber = Amount::parse("99.9").unwrap();
        assert_eq!(game.advance(1).stock.timber.micros(), 100_000_000);
        assert_eq!(game.advance(1).stock.timber.micros(), 100_100_000);
        assert_eq!(game.advance(1).stock.timber.micros(), 100_199_900);
    }

    #[test]
    fn splitting_time_changes_nothing() {
        let mut start = settled();
        start.dispatch(build(EAST, "lumberjack")).unwrap();
        start.state.run.stock = units(0, 0);
        let mut whole = start.clone();
        whole.advance(5000);
        for split in [0, 1, 499, 500, 501, 4999] {
            let mut parts = start.clone();
            parts.advance(split);
            parts.advance(5000 - split);
            assert_eq!(parts.state.run, whole.state.run);
        }
        // Long enough to have passed the cap.
        assert!(whole.state.run.stock.timber > whole.cap().timber);
    }

    /// Every tile is full of the wrong thing and too upgraded to go on.
    #[test]
    fn destroying_leads_out_of_a_dead_end() {
        let mut game = settled();
        let tiles: Vec<Hex> = game.state.run.owned.iter().copied().collect();
        for tile in tiles {
            if tile != Hex::CENTRE {
                let placed = Placed {
                    building: "smelter".to_owned(),
                    level: 20,
                };
                game.state.run.buildings.insert(tile, placed);
            }
        }
        game.state.run.stock = units(0, 0);
        game.advance(20_000);
        assert!(game.check(&Action::Upgrade { tile: WEST }).is_err());
        game.dispatch(Action::Destroy { tile: WEST }).unwrap();
        assert!(game.dispatch(build(WEST, "warehouse")).is_ok());
    }

    /// The largest map the data allows, filled with one building type.
    #[test]
    fn a_full_map_still_has_a_next_price() {
        let mut data = GameData::clone(&game(units(0, 0)).data);
        let largest = data.tables.claim.timber.len();
        data.maps.get_mut("test").unwrap().tiles = u16::try_from(largest).unwrap();
        let mut game = Game::new(data, "test", 1).unwrap();
        let tiles: Vec<Hex> = game.state.run.map.keys().copied().collect();
        for tile in tiles {
            game.take(tile);
            if tile != Hex::CENTRE {
                game.state.run.stock = PerResource::default().map(|_| Amount::MAX);
                game.dispatch(build(tile, "warehouse")).unwrap();
            }
        }
        assert_eq!(game.state.run.buildings.len(), largest - 1);
        assert!(game.view().build_costs["warehouse"].timber > Amount::ZERO);
    }

    fn buy(upgrade: &str) -> Action {
        Action::BuyUpgrade {
            upgrade: upgrade.to_owned(),
        }
    }

    fn start_run() -> Action {
        let map = "test".to_owned();
        Action::StartRun { map }
    }

    #[test]
    fn churches_give_relics_for_their_levels_and_their_faith() {
        let mut game = settled();
        assert_eq!(game.view().relics.next_in_ticks, None);
        game.dispatch(build(WEST, "church")).unwrap();
        let upgrade = Action::Upgrade { tile: WEST };
        for expected in [1, 3, 6, 10] {
            assert_eq!(game.view().relics.from_churches, expected);
            game.dispatch(upgrade.clone()).unwrap();
        }
        // Destroying and building again doesn't add up.
        game.dispatch(Action::Destroy { tile: WEST }).unwrap();
        assert_eq!(game.view().relics.from_churches, 0);
        let diff = game.dispatch(build(WEST, "church")).unwrap();
        assert_eq!(diff.relics.from_churches, 1);

        // 0.02 per second. The first relic needs 60, the second 75.
        assert_eq!(diff.relics.next_in_ticks, Some(30_000));
        let relics = game.advance(29_999).relics;
        assert_eq!((relics.from_faith, relics.next_in_ticks), (0, Some(1)));
        let relics = game.advance(1).relics;
        assert_eq!((relics.from_faith, relics.next_in_ticks), (1, Some(37_500)));
        let relics = game.advance(37_400).relics;
        assert_eq!(relics.faith.to_string(), "134.8");
        assert_eq!(relics.towards_next.to_string(), "74.8");
        assert_eq!(relics.next_needs, Some(units(75, 0).timber));
        assert_eq!(relics.faith_per_second.to_string(), "0.02");
        assert_eq!(game.advance(100).relics.from_faith, 2);

        // An upgrade makes each relic need less than the ×1.25 of before. The
        // first one still needs 60, and the second one 69 now.
        game.bonuses.faith_growth = 40;
        let relics = game.view().relics;
        assert_eq!(relics.from_faith, 2);
        assert_eq!(relics.towards_next.to_string(), "6");
        assert_eq!(relics.next_needs, Amount::parse("79.35").ok());
    }

    #[test]
    fn land_can_make_a_building_on_it_better() {
        let mut data = GameData::clone(&game(units(0, 0)).data);
        let ground = &mut data.terrain.get_mut("forest").unwrap().income;
        (ground.timber, ground.stone) = (50, 100);
        let mut game = Game::new(data, "test", 1).unwrap();
        game.state.run.stock = same(1000);
        game.state.run.map.insert(EAST, "forest".to_owned());
        game.state.run.owned.insert(EAST);
        let before = game.view().full_income_per_second;
        game.dispatch(build(EAST, "lumberjack")).unwrap();
        let after = game.view().full_income_per_second;
        let rate = game.data.buildings["lumberjack"]
            .produces_per_second
            .clone();
        let more = after.minus(&before);
        assert_eq!(more, rate.unwrap().map(|made| percent_of(made, 150)));
    }

    #[test]
    fn several_levels_at_once_cost_the_same_as_one_by_one() {
        let mut game = Game::new(test_data(), "first", 1).unwrap();
        let tile = EAST;
        let to = |level| Action::UpgradeTo { tile, level };
        game.take(tile);
        assert_refused(&mut game, to(2), Reason::NoBuilding);
        assert_eq!(game.affordable_level(tile), None);
        let building = "warehouse".to_owned();
        let placed = Placed { building, level: 1 };
        game.state.run.buildings.insert(tile, placed);
        let amount = Amount::parse("500").unwrap();
        game.state.run.stock = PerResource::default().map(|_: Amount| amount);

        let mut slow = game.clone();
        while slow.dispatch(Action::Upgrade { tile }).is_ok() {}
        let level = slow.state.run.buildings[&tile].level;
        assert!(level > 3);
        assert_eq!(game.affordable_level(tile), Some(level));
        let preview = game.preview(&to(level)).unwrap();
        let too_far = game.check(&to(level + 1));
        assert!(matches!(too_far, Err(Reason::CannotAfford { .. })));
        for impossible in [0, 1, 41, u16::MAX] {
            assert_refused(&mut game, to(impossible), Reason::MaxLevel);
        }
        let diff = game.dispatch(to(level)).unwrap();
        assert_eq!(diff.cap, preview.after.cap);
        assert_eq!(game.state.run.stock, slow.state.run.stock);
        assert_eq!(game.state.run.buildings, slow.state.run.buildings);
        assert_eq!(game.affordable_level(tile), Some(level));
    }

    #[test]
    fn setting_sail_ends_the_run_and_starts_another() {
        let mut game = settled();
        game.dispatch(build(WEST, "church")).unwrap();
        game.dispatch(Action::Upgrade { tile: WEST }).unwrap();
        assert_refused(&mut game, buy("more_stone"), Reason::RunNotEnded);
        assert_refused(&mut game, start_run(), Reason::RunNotEnded);

        let diff = game.dispatch(Action::SetSail).unwrap();
        assert!(diff.ended);
        assert_eq!(diff.relics.owned, 3);
        // Time stands still, and nothing else can be done with the old run.
        let before = game.state.clone();
        game.advance(100);
        assert_eq!(game.state, before);
        assert_refused(&mut game, Action::SetSail, Reason::RunEnded);
        assert_refused(&mut game, build(EAST, "lumberjack"), Reason::RunEnded);

        assert_refused(&mut game, buy("luck"), Reason::UnknownUpgrade);
        let upgrade = "more_stone".to_owned();
        let locked = Reason::Locked { upgrade };
        assert_refused(&mut game, buy("mountain_quarry"), locked);
        assert_refused(&mut game, buy("smelter"), Reason::MaxLevel);
        for left in [2, 1] {
            let diff = game.dispatch(buy("more_stone")).unwrap();
            assert_eq!(diff.relics.owned, left);
        }
        let poor = Reason::NotEnoughRelics { missing: 1 };
        assert_refused(&mut game, buy("more_stone"), poor);
        let map = "nowhere".to_owned();
        assert_refused(&mut game, Action::StartRun { map }, Reason::UnknownMap);

        let diff = game.dispatch(start_run()).unwrap();
        assert_eq!(diff, game.view());
        assert!(!diff.ended);
        assert_eq!((diff.tick, diff.stock), (0, units(30, 15)));
        assert_eq!((diff.relics.owned, diff.relics.from_churches), (1, 0));
        // Core only: 0.5 stone and 30% more.
        assert_eq!(diff.income_per_second, micros(1_000_000, 650_000, 0));
        // What was seen stays visible.
        assert_eq!(diff.tiles.len(), 20);
        assert_eq!(diff.tiles.values().filter(|t| t.owned).count(), 1);
    }

    #[test]
    fn previews_show_exactly_what_happens() {
        let mut game = settled();
        let mill = Hex { q: 1, r: -1 };
        for action in [
            build(EAST, "lumberjack"),
            // Counts what it does for the lumberjack next to it.
            build(mill, "lumber_mill"),
            Action::Upgrade { tile: EAST },
            build(WEST, "warehouse"),
            build(SOUTH, "church"),
            Action::Upgrade { tile: SOUTH },
            Action::Destroy { tile: mill },
        ] {
            let preview = game.preview(&action).unwrap();
            assert_eq!(preview.before, game.totals());
            assert_ne!(preview.before, preview.after);
            game.dispatch(action).unwrap();
            assert_eq!(preview.after, game.totals());
        }
        assert_eq!(game.preview(&build(EAST, "quarry")), None);
        assert_eq!(game.preview(&Action::Claim { tile: EAST }), None);
        assert_eq!(game.preview(&Action::Upgrade { tile: mill }), None);
        assert_eq!(game.preview(&Action::SetSail), None);
        assert_eq!(game.preview(&build(mill, "casino")), None);

        // Also for land that isn't yours, and without enough resources.
        game.state.run.stock = units(0, 0);
        game.state.run.owned.remove(&mill);
        assert!(game.preview(&build(mill, "church")).is_some());
        let outside = Hex { q: 30, r: 0 };
        assert_eq!(game.preview(&build(outside, "church")), None);
    }

    #[test]
    fn a_price_fits_up_to_the_cap_or_what_you_have() {
        let mut game = settled();
        game.state.run.stock = units(0, 0);
        let cap = game.cap().stone.micros();
        let room = |game: &Game, stone: i64| {
            let stone = Amount::from_micros(stone).unwrap();
            let cost = PerResource {
                stone,
                ..PerResource::default()
            };
            let room = game.room_for(&cost);
            assert_eq!(room.timber, Room::Fits);
            room.stone
        };
        assert_eq!(room(&game, cap), Room::Fits);
        assert_eq!(room(&game, cap + 1), Room::Slowly);
        assert_eq!(room(&game, 3 * cap - 1), Room::Slowly);
        assert_eq!(room(&game, 3 * cap), Room::Never);
        game.state.run.stock.stone = Amount::from_micros(4 * cap).unwrap();
        assert_eq!(room(&game, 4 * cap), Room::Fits);
        assert_eq!(room(&game, 4 * cap + 1), Room::Never);
    }

    #[test]
    fn buildings_are_better_on_claimed_ruins() {
        let mut game = settled();
        let mill = Hex { q: 1, r: -1 };
        for action in [
            build(EAST, "lumberjack"),
            build(mill, "lumber_mill"),
            build(WEST, "warehouse"),
            build(SOUTH, "church"),
        ] {
            game.dispatch(action).unwrap();
        }
        let base = game.data.economy.base_cap;
        let plain = game.clone();
        // The numbers of the test data are older than this rule.
        assert_eq!(game.data.economy.ruins_bonus, 0);
        game.state.run.claimed_ruins = [EAST, mill, WEST, SOUTH].into();
        assert_eq!(game.totals().cap, plain.totals().cap);
        assert_eq!(game.full_income(), plain.full_income());
        Arc::make_mut(&mut game.data).economy.ruins_bonus = 30;
        let ruins = |tiles: &[Hex]| {
            let mut game = game.clone();
            game.state.run.claimed_ruins = tiles.iter().copied().collect();
            game
        };
        let more = |amount| percent_of(amount, 130);
        let none = ruins(&[]);
        assert_eq!(none.totals(), plain.totals());

        // Only the room of the warehouse itself, on top of upgrades.
        for storage in [0, 50] {
            let room = |game: &Game| {
                let mut game = game.clone();
                game.bonuses.storage = storage;
                game.cap().stone.saturating_sub(base)
            };
            assert_eq!(room(&ruins(&[WEST])), more(room(&none)));
        }
        let church = ruins(&[SOUTH]);
        assert_eq!(church.faith_per_tick(), more(none.faith_per_tick()));
        assert_eq!(
            church.view().tiles[&SOUTH]
                .building
                .as_ref()
                .unwrap()
                .on_ruins,
            30
        );

        // Rounded after counting the levels.
        let boost = none.boost(EAST, "lumberjack");
        assert_eq!(ruins(&[mill]).boost(EAST, "lumberjack"), boost * 130 / 100);
        // Also before it is built.
        let gives = |mut game: Game| {
            game.state.run.buildings.remove(&mill);
            game.preview(&build(mill, "lumber_mill")).unwrap().gives
        };
        assert_eq!(gives(none.clone()), Some(boost));
        assert_eq!(gives(ruins(&[mill])), Some(boost * 130 / 100));
        let mut small = ruins(&[mill]);
        let data = Arc::make_mut(&mut small.data);
        let info = data.buildings.get_mut("lumber_mill").unwrap();
        info.boosts.as_mut().unwrap().percent = 6;
        for (level, expected) in [(1, 7), (2, 15), (5, 39)] {
            small.state.run.buildings.get_mut(&mill).unwrap().level = level;
            assert_eq!(small.boost(EAST, "lumberjack"), expected);
        }

        // Of the income, only what the lumberjack makes, not the castle.
        let made = |game: &Game| {
            let mut without = game.clone();
            without.state.run.buildings.remove(&EAST);
            let without = without.full_income().timber;
            game.full_income().timber.saturating_sub(without)
        };
        assert_eq!(made(&ruins(&[EAST])), more(made(&none)));
    }

    #[test]
    fn a_town_hall_gains_nothing_from_ruins() {
        let mut data = GameData::clone(&settled().data);
        data.economy.ruins_bonus = 30;
        let info = data.buildings.get_mut("warehouse").unwrap();
        info.capacity = None;
        info.town_hall = Some(crate::TownHall { percent: 2 });
        let mut game = settled();
        game.data = Arc::new(data);
        for (tile, building) in [(WEST, "warehouse"), (SOUTH, "church")] {
            let building = building.to_owned();
            let placed = Placed { building, level: 1 };
            game.state.run.buildings.insert(tile, placed);
        }
        let income = game.full_income();
        game.state.run.claimed_ruins.insert(WEST);
        assert_eq!(game.full_income(), income);
        assert_eq!(game.ruins_add(WEST, "warehouse"), 0);
    }

    #[test]
    fn ruins_are_claimed_once_per_run_and_become_land() {
        let mut data = GameData::clone(&game(units(0, 0)).data);
        let fixed = [(EAST, "ruins".to_owned())].into();
        data.maps.get_mut("test").unwrap().fixed = fixed;
        let mut game = Game::new(data, "test", 1).unwrap();
        let claim = Action::ClaimRuins { tile: EAST };
        let church = build(EAST, "church");

        for owned in [2, 4] {
            rich(&mut game);
            // Shows what it gives before you own the land.
            let preview = game.preview(&claim).unwrap();
            assert_eq!(preview.cost, micros(0, 0, 200_000_000));
            assert_eq!((preview.before.relics, preview.after.relics), (0, 2));
            assert_refused(&mut game, claim.clone(), Reason::NotOwned);

            let diff = game.dispatch(Action::Claim { tile: EAST }).unwrap();
            assert_eq!(diff.relics.from_ruins, 0);
            assert_refused(&mut game, church.clone(), Reason::WrongTerrain);
            game.state.run.stock = micros(0, 0, 199_000_000);
            let missing = micros(0, 0, 1_000_000);
            let poor = Reason::CannotAfford { missing };
            assert_refused(&mut game, claim.clone(), poor);

            rich(&mut game);
            let diff = game.dispatch(claim.clone()).unwrap();
            assert_eq!(diff.relics.from_ruins, 2);
            assert_eq!(diff.tiles[&EAST].terrain, "plains");
            assert_eq!(game.preview(&claim), None);
            assert_refused(&mut game, claim.clone(), Reason::NoRuins);
            game.dispatch(church.clone()).unwrap();
            game.dispatch(Action::Destroy { tile: EAST }).unwrap();

            let loaded = Game::load(game.data.clone(), &game.save()).unwrap();
            assert_eq!(loaded.view(), game.view());
            let diff = game.dispatch(Action::SetSail).unwrap();
            assert_eq!(diff.relics.owned, owned);
            let diff = game.dispatch(start_run()).unwrap();
            assert_eq!(diff.relics.from_ruins, 0);
            assert_eq!(diff.tiles[&EAST].terrain, "ruins");
        }
    }

    #[test]
    fn ruins_farther_away_give_more() {
        let mut data = GameData::clone(&game(units(0, 0)).data);
        let ruins = data.terrain.get_mut("ruins").unwrap().ruins.as_mut();
        let prize = |relics, timber| RuinsPrize {
            relics,
            loose: 0,
            cost: units(timber, 0),
        };
        ruins.unwrap().by_distance = vec![prize(1, 10), prize(5, 70)];
        let tiles = [EAST, FAR_EAST, Hex { q: 3, r: 0 }];
        let fixed = tiles.map(|tile| (tile, "ruins".to_owned()));
        data.maps.get_mut("test").unwrap().fixed = fixed.into();
        let mut game = Game::new(data, "test", 1).unwrap();
        // The last one is beyond the list, so it is like the one before.
        for (tile, timber, total) in [(tiles[0], 10, 1), (tiles[1], 70, 6), (tiles[2], 70, 11)] {
            rich(&mut game);
            game.dispatch(Action::Claim { tile }).unwrap();
            let claim = Action::ClaimRuins { tile };
            assert_eq!(game.check(&claim), Ok(units(timber, 0)));
            let diff = game.dispatch(claim).unwrap();
            assert_eq!(diff.relics.from_ruins, total);
        }
    }

    /// The test map with a harbour building, and water in the east.
    fn by_the_water(stock: PerResource<Amount>) -> Game {
        let mut data = GameData::clone(&game(stock.clone()).data);
        let mut harbour = data.buildings["quarry"].clone();
        harbour.produces_per_second = None;
        harbour.capacity = None;
        harbour.harbour = true;
        harbour.terrain = vec!["water".to_owned()];
        data.buildings.insert("harbour".to_owned(), harbour);
        let mut table = data.tables.buildings["quarry"].clone();
        table.capacity = None;
        data.tables.buildings.insert("harbour".to_owned(), table);
        let mut game = Game::new(data, "test", 1).unwrap();
        game.state.run.stock = stock;
        for tile in [EAST, FAR_EAST] {
            game.state.run.map.insert(tile, "water".to_owned());
        }
        game
    }

    #[test]
    fn a_bridge_opens_the_other_side() {
        let mut data = GameData::clone(&by_the_water(same(1_000_000)).data);
        let mut bridge = data.buildings["harbour"].clone();
        (bridge.harbour, bridge.bridge) = (false, true);
        data.buildings.insert("bridge".to_owned(), bridge);
        let table = data.tables.buildings["harbour"].clone();
        data.tables.buildings.insert("bridge".to_owned(), table);
        let mut game = Game::new(data, "test", 1).unwrap();
        game.state.run.stock = same(1_000_000);
        // A river through all tiles with q = 1, and a pond in the west.
        let far = FAR_EAST;
        let run = &mut game.state.run;
        let pond = Hex { q: -2, r: 1 };
        for tile in run.map.keys().copied().collect::<Vec<Hex>>() {
            let water = tile.q == 1 || tile == pond;
            let terrain = if water { "water" } else { "plains" };
            run.map.insert(tile, terrain.to_owned());
        }
        let shore = Hex { q: -1, r: 1 };
        game.take(shore);
        let own = |tile| Action::Claim { tile };
        let claim = own(far);
        assert_rejected_action(&mut game, claim.clone(), Reason::Hidden);
        assert_rejected_action(&mut game, build(shore, "bridge"), Reason::WrongTerrain);
        assert_rejected_action(&mut game, build(EAST, "bridge"), Reason::NotOwned);
        // All land around the pond is within reach already.
        for tile in [Hex { q: -2, r: 0 }, Hex { q: -2, r: 2 }] {
            game.take(tile);
        }
        game.dispatch(own(pond)).unwrap();
        assert_rejected_action(&mut game, build(pond, "bridge"), Reason::NoOtherSide);

        // The water alone leads nowhere.
        game.dispatch(own(EAST)).unwrap();
        assert_rejected_action(&mut game, claim.clone(), Reason::NotAdjacent);
        game.dispatch(build(EAST, "bridge")).unwrap();
        assert!(game.check(&claim).is_ok());
        game.dispatch(Action::Destroy { tile: EAST }).unwrap();
        assert_rejected_action(&mut game, claim.clone(), Reason::NotAdjacent);

        game.dispatch(build(EAST, "bridge")).unwrap();
        assert_rejected_action(&mut game, Action::Upgrade { tile: EAST }, Reason::MaxLevel);
        assert_rejected_action(&mut game, Action::SetSail, Reason::NoHarbour);
        // Another one farther along, where the first doesn't reach.
        let second = Hex { q: 1, r: -2 };
        game.take(Hex { q: 0, r: -1 });
        game.dispatch(own(second)).unwrap();
        game.dispatch(build(second, "bridge")).unwrap();
        game.dispatch(Action::Destroy { tile: second }).unwrap();

        game.dispatch(claim).unwrap();
        game.dispatch(Action::Destroy { tile: EAST }).unwrap();
        // The land stays yours, and leads on without the bridge.
        assert!(game.view().tiles[&far].owned);
        let next = Hex { q: 2, r: -1 };
        game.dispatch(Action::Claim { tile: next }).unwrap();
        // The way to it can't be given back, only its end.
        let surrender = |tile| Action::Surrender { tile };
        assert_rejected_action(&mut game, surrender(EAST), Reason::CutsOff);
        for tile in [next, far, EAST] {
            game.dispatch(surrender(tile)).unwrap();
        }
    }

    /// All on plains, owned and free of charge.
    fn built(change: impl Fn(&mut crate::Building), placed: &[(Hex, &str, u16)]) -> Game {
        let mut data = GameData::clone(&game(units(0, 0)).data);
        let mut special = data.buildings["lumber_mill"].clone();
        change(&mut special);
        data.buildings.insert("special".to_owned(), special);
        let table = data.tables.buildings["lumber_mill"].clone();
        data.tables.buildings.insert("special".to_owned(), table);
        data.upgrades.clear();
        let mut game = Game::new(data, "test", 1).unwrap();
        game.state.run.stock = same(1_000_000);
        for &(tile, building, level) in placed {
            game.take(tile);
            let building = building.to_owned();
            let placed = Placed { building, level };
            game.state.run.buildings.insert(tile, placed);
        }
        game
    }

    #[test]
    fn later_levels_can_make_more_than_the_first() {
        let mut game = small_core();
        let mut data = GameData::clone(&game.data);
        data.economy.later_levels = 2;
        game.data = data.into();
        game.take(EAST);
        let before = game.full_income();
        for (level, times) in [(1, 1), (2, 3), (4, 7)] {
            let building = "lumberjack".to_owned();
            let placed = Placed { building, level };
            game.state.run.buildings.insert(EAST, placed);
            let made = game.full_income().minus(&before).timber.micros();
            assert_eq!(made, times * 100_000, "at level {level}");
        }
    }

    #[test]
    fn levels_can_multiply_what_a_building_makes() {
        let mut game = small_core();
        let mut data = GameData::clone(&game.data);
        data.economy.later_levels = 2;
        data.economy.income_growth = Some(Amount::parse("1.5").unwrap());
        game.data = data.into();
        game.take(EAST);
        let before = game.full_income();
        for (level, made) in [(1, 100_000), (2, 150_000), (4, 337_500)] {
            let building = "lumberjack".to_owned();
            let placed = Placed { building, level };
            game.state.run.buildings.insert(EAST, placed);
            let more = game.full_income().minus(&before).timber.micros();
            assert_eq!(more, made, "at level {level}");
        }
    }

    #[test]
    fn a_building_can_need_a_core_level() {
        let mut game = small_core();
        let mut data = GameData::clone(&game.data);
        data.buildings.get_mut("warehouse").unwrap().core_level = 2;
        game.data = data.into();
        game.take(EAST);
        assert_eq!(game.view().core.opens, ["warehouse"]);
        let action = build(EAST, "warehouse");
        assert_refused(
            &mut game,
            action.clone(),
            Reason::CoreTooLow { core_level: 2 },
        );
        assert!(game.preview(&action).is_some());
        game.dispatch(Action::Upgrade { tile: Hex::CENTRE })
            .unwrap();
        assert!(game.view().core.opens.is_empty());
        game.dispatch(action).unwrap();
    }

    #[test]
    fn a_town_hall_counts_different_neighbours() {
        let hall = |building: &mut crate::Building| {
            building.boosts = None;
            building.town_hall = Some(crate::TownHall { percent: 5 });
        };
        let west = Hex { q: -1, r: 0 };
        let mut game = built(
            hall,
            &[
                (EAST, "special", 2),
                (FAR_EAST, "warehouse", 1),
                (Hex { q: 1, r: 1 }, "quarry", 1),
                (Hex { q: 0, r: 1 }, "quarry", 1),
                (west, "mine", 1),
            ],
        );
        // Two types next to it, at level 2.
        let adds = |game: &Game| {
            let view = game.view().tiles[&EAST].building.clone();
            view.unwrap().adds
        };
        assert_eq!(adds(&game), 20);
        let with = game.full_income();
        assert_rejected_action(&mut game, build(EAST, "special"), Reason::HasBuilding);
        let free = Hex { q: 0, r: -1 };
        game.take(free);
        assert_rejected_action(&mut game, build(free, "special"), Reason::OnlyOne);
        // Otherwise the bots would wait for it forever.
        assert_eq!(game.preview(&build(free, "special")), None);
        game.dispatch(Action::Destroy { tile: FAR_EAST }).unwrap();
        assert_eq!(adds(&game), 10);
        game.dispatch(Action::Destroy { tile: EAST }).unwrap();
        let without = game.full_income();
        assert_eq!(with, without.map(|amount| percent_of(amount, 120)));
    }

    #[test]
    fn the_core_can_be_a_warehouse() {
        let mut game = small_core();
        let base = game.cap();
        let table = game.data.tables.buildings["warehouse"].capacity.clone();
        let table = table.unwrap();
        let room = |levels: usize| {
            let added = (0..levels).map(|level| table.entry(level).unwrap());
            let all = added.fold(base.clone(), |sum, more| sum.plus(&more));
            all.map(Amount::whole_units)
        };
        // More levels are worth nothing without the warehouse itself.
        game.bonuses.core_warehouse_levels = 2;
        assert_eq!(game.cap(), base);
        game.bonuses.core_warehouse_levels = 0;
        game.bonuses.core_warehouse = Some("warehouse".to_owned());
        assert_eq!(game.cap(), room(1));

        // It grows with the core, and the preview of that says so.
        let upgrade = Action::Upgrade { tile: Hex::CENTRE };
        let preview = game.preview(&upgrade).unwrap();
        assert_eq!(preview.after.cap, room(2));
        let diff = game.dispatch(upgrade).unwrap();
        assert_eq!(diff.cap, room(2));
        game.bonuses.core_warehouse_levels = 2;
        assert_eq!(game.cap(), room(4));

        // A level of the core can be a better warehouse than its number says.
        let data = Arc::make_mut(&mut game.data);
        data.economy.core_levels[1].warehouse_level = Some(5);
        assert_eq!(game.cap(), room(7));

        // What makes warehouses better counts here too.
        let without = game.cap().minus(&base);
        game.bonuses.storage = 100;
        assert_eq!(game.cap(), base.plus(&without).plus(&without));
    }

    #[test]
    fn a_watchtower_reaches_farther_than_the_core() {
        let tower = |building: &mut crate::Building| {
            building.boosts = None;
            building.watchtower = Some(crate::Watchtower {
                near: 1,
                farther: 1,
            });
        };
        let mut game = built(tower, &[(EAST, "special", 1), (SOUTH, "quarry", 1)]);
        let data = Arc::make_mut(&mut game.data);
        let mut next = data.economy.core_levels[0].clone();
        next.claim_distance = 2;
        data.economy.core_levels[0].claim_distance = 1;
        data.economy.core_levels.push(next);
        for tile in [FAR_EAST, Hex { q: 1, r: 1 }] {
            assert!(game.view().watched.contains(&tile));
            game.dispatch(Action::Claim { tile }).unwrap();
        }
        // A higher core moves what the tower adds, and previews say so.
        let core = Action::Upgrade { tile: Hex::CENTRE };
        let next = game.preview(&core).unwrap().after.watched;
        assert_ne!(next, game.view().watched);
        game.state.run.core_level += 1;
        assert_eq!(next, game.view().watched);
        game.state.run.core_level -= 1;
        // Not next to the tower.
        let other = Hex { q: -1, r: 2 };
        let result = game.check(&Action::Claim { tile: other });
        assert!(matches!(result, Err(Reason::TooFar { .. })));
        let upgrade = Action::Upgrade { tile: EAST };
        assert_rejected_action(&mut game, upgrade, Reason::MaxLevel);
        game.dispatch(Action::Destroy { tile: EAST }).unwrap();
        assert!(game.view().watched.is_empty());
        // The land stays yours.
        assert!(game.view().tiles[&FAR_EAST].owned);
    }

    #[test]
    fn land_can_be_surrendered_unless_that_cuts_off_other_land() {
        let mut game = game(units(1000, 1000));
        let surrender = |tile| Action::Surrender { tile };
        assert_rejected_action(&mut game, surrender(EAST), Reason::NotOwned);
        assert_rejected_action(&mut game, surrender(Hex::CENTRE), Reason::IsCore);
        let price = game.claim_cost();
        for tile in [EAST, FAR_EAST] {
            game.dispatch(Action::Claim { tile }).unwrap();
        }
        assert_rejected_action(&mut game, surrender(EAST), Reason::CutsOff);
        game.state.run.claimed_ruins.insert(FAR_EAST);
        assert_rejected_action(&mut game, surrender(FAR_EAST), Reason::KeptForGood);
        game.state.run.claimed_ruins.clear();
        let placed = Placed {
            building: "quarry".to_owned(),
            level: 1,
        };
        game.state.run.buildings.insert(FAR_EAST, placed);
        assert_rejected_action(&mut game, surrender(FAR_EAST), Reason::HasBuilding);
        game.dispatch(Action::Destroy { tile: FAR_EAST }).unwrap();

        let stock = game.stock().clone();
        let diff = game.dispatch(surrender(FAR_EAST)).unwrap();
        assert!(!diff.tiles[&FAR_EAST].owned);
        assert_eq!(*game.stock(), stock);
        game.dispatch(surrender(EAST)).unwrap();
        assert_eq!(game.claim_cost(), price);
    }

    #[test]
    fn a_harbour_stands_on_water_that_you_claim() {
        let mut game = by_the_water(units(1000, 1000));
        game.dispatch(Action::Claim { tile: SOUTH }).unwrap();
        assert_rejected_action(&mut game, build(SOUTH, "harbour"), Reason::WrongTerrain);
        assert_rejected_action(&mut game, build(EAST, "harbour"), Reason::NotOwned);
        assert_rejected_action(&mut game, build(EAST, "quarry"), Reason::NotOwned);
        // It costs as much as land, and makes the next claim more expensive.
        let price = game.claim_cost();
        game.dispatch(Action::Claim { tile: EAST }).unwrap();
        assert_ne!(game.claim_cost(), price);
        assert_rejected_action(&mut game, build(EAST, "quarry"), Reason::WrongTerrain);
        game.dispatch(build(EAST, "harbour")).unwrap();
        let view = &game.view().tiles[&EAST];
        assert_eq!(view.building.as_ref().unwrap().upgrade_cost, None);
        // Water that touches only water.
        let far = Action::Claim { tile: FAR_EAST };
        assert_rejected_action(&mut game, far, Reason::NotAdjacent);
        assert_rejected_action(&mut game, build(EAST, "harbour"), Reason::HasBuilding);
        let upgrade = Action::Upgrade { tile: EAST };
        assert_rejected_action(&mut game, upgrade, Reason::MaxLevel);

        let data = game.data.clone();
        assert_eq!(
            Game::load(data, &game.save()).unwrap().state(),
            game.state()
        );
    }

    #[test]
    fn water_next_to_your_land_is_never_too_far() {
        let mut game = by_the_water(units(1000, 1000));
        Arc::make_mut(&mut game.data).economy.core_levels[0].claim_distance = 1;
        let south = Hex { q: 0, r: 2 };
        let shore = Hex { q: 0, r: 1 };
        game.take(shore);
        let claim = Action::Claim { tile: south };
        let too_far = game.check(&claim);
        assert!(matches!(too_far, Err(Reason::TooFar { .. })));
        game.state.run.map.insert(south, "water".to_owned());
        game.dispatch(claim).unwrap();
        game.dispatch(build(south, "harbour")).unwrap();
    }

    #[test]
    fn setting_sail_needs_the_only_harbour() {
        let mut game = by_the_water(units(1000, 1000));
        game.dispatch(Action::Claim { tile: SOUTH }).unwrap();
        assert_rejected_action(&mut game, Action::SetSail, Reason::NoHarbour);
        game.take(EAST);
        game.dispatch(build(EAST, "harbour")).unwrap();
        let other = Hex { q: 0, r: 1 };
        game.state.run.map.insert(other, "water".to_owned());
        game.take(other);
        assert_rejected_action(&mut game, build(other, "harbour"), Reason::OnlyOne);
        // It can move.
        game.dispatch(Action::Destroy { tile: EAST }).unwrap();
        assert_rejected_action(&mut game, Action::SetSail, Reason::NoHarbour);
        game.dispatch(build(other, "harbour")).unwrap();
        game.dispatch(Action::SetSail).unwrap();
        assert!(game.view().ended);
    }

    #[test]
    fn each_run_has_to_be_worth_more_before_it_can_end() {
        let mut data = GameData::clone(&game(units(0, 0)).data);
        let level = data.economy.core_levels[0].clone();
        data.economy.core_levels = vec![level; 3];
        data.economy.core_levels[1].relics = 1;
        data.economy.core_levels[2].relics = 2;
        data.economy.sail = crate::SailMinimum {
            first: 1,
            more: 1,
            most: 2,
        };
        let mut game = Game::new(data, "test", 1).unwrap();
        let upgrade = Action::Upgrade { tile: Hex::CENTRE };
        // The third run needs no more than the second.
        for needed in [1, 2, 2] {
            assert_eq!(game.view().relics.needed, needed);
            for _ in 0..needed {
                let too_few = Reason::TooFewRelics { needed };
                assert_refused(&mut game, Action::SetSail, too_few);
                game.dispatch(upgrade.clone()).unwrap();
            }
            game.dispatch(Action::SetSail).unwrap();
            game.dispatch(start_run()).unwrap();
        }
    }

    #[test]
    fn a_map_can_need_an_upgrade_and_that_relics_spent() {
        let mut data = GameData::clone(&game(units(0, 0)).data);
        let mut chart = data.upgrades["more_stone"].clone();
        chart.effect = crate::Effect::Map("far".to_owned());
        chart.requires = vec!["more_stone".to_owned()];
        chart.spend_first = 2;
        data.upgrades.insert("chart".to_owned(), chart);
        let far = data.maps["test"].clone();
        data.maps.insert("far".to_owned(), far);
        let mut game = Game::new(data, "test", 1).unwrap();
        game.state.meta.relics = 9;
        // Hidden like any other, until something it grows from is bought.
        assert!(!game.shrine().upgrades.contains_key("chart"));
        let left = |spent| Some(Spending { spent, needed: 2 });
        let map = "far".to_owned();
        let (start, chart) = (Action::StartRun { map }, buy("chart"));

        game.dispatch(Action::SetSail).unwrap();
        let upgrade = "chart".to_owned();
        assert_refused(&mut game, start.clone(), Reason::Locked { upgrade });
        // Someone who got there by cheating has to leave again.
        let here = std::mem::replace(&mut game.state.run.map_id, "far".to_owned());
        assert_eq!(game.shrine().next_map, "first");
        game.state.run.map_id = here;
        // Each level of `more_stone` costs 1.
        game.dispatch(buy("more_stone")).unwrap();
        assert_eq!(game.shrine().upgrades["chart"].spend_first, left(1));
        assert_refused(&mut game, chart.clone(), Reason::TooFewSpent { needed: 2 });
        // Having the relics isn't enough. They must be spent.
        assert_eq!(game.view().relics.owned, 8);
        game.dispatch(buy("more_stone")).unwrap();
        assert_eq!(game.shrine().upgrades["chart"].spend_first, None);
        game.dispatch(chart).unwrap();
        game.dispatch(start).unwrap();
        assert_eq!(game.map_id(), "far");
    }

    #[test]
    fn an_upgrade_can_need_two_others() {
        let mut data = GameData::clone(&game(units(0, 0)).data);
        let mut both = data.upgrades["more_stone"].clone();
        both.requires = vec!["more_stone".to_owned(), "smelter".to_owned()];
        data.upgrades.insert("both".to_owned(), both);
        let mut game = Game::new(data, "test", 1).unwrap();
        game.state.meta.relics = 99;
        game.dispatch(Action::SetSail).unwrap();
        assert!(!game.shrine().upgrades.contains_key("both"));
        game.dispatch(buy("smelter")).unwrap();
        // Now you can see it, and what is missing.
        let needs = &game.shrine().upgrades["both"].needs;
        assert_eq!(*needs, [game.data.upgrades["more_stone"].name.clone()]);
        let upgrade = "more_stone".to_owned();
        assert_refused(&mut game, buy("both"), Reason::Locked { upgrade });
        game.dispatch(buy("more_stone")).unwrap();
        assert!(game.shrine().upgrades["both"].needs.is_empty());
        game.dispatch(buy("both")).unwrap();
    }

    #[test]
    fn a_market_sells_what_is_above_its_cap() {
        let mut data = GameData::clone(&game(units(0, 0)).data);
        let church = data.buildings.get_mut("church").unwrap();
        church.faith_per_second = None;
        church.trades = Some(crate::Trades {
            percent: 20,
            returns: 50,
        });
        let mut game = Game::on_map(
            data.clone().into(),
            "test",
            1,
            settled().state.run.map.clone(),
            BTreeSet::new(),
            Meta::default(),
        );
        game.state.run.buildings = BTreeMap::from([(
            EAST,
            Placed {
                building: "church".to_owned(),
                level: 2,
            },
        )]);
        // Nothing is above its cap of 100.
        game.state.run.stock = units(90, 50);
        assert_eq!(game.view().trade, None);

        // The core makes 1 timber per second, almost, because of the soft cap.
        // 40% of that is sold.
        game.state.run.stock = micros(100_100_000, 50_000_000, 0);
        let trade = game.view().trade.unwrap();
        let amount = |text| Amount::parse(text).unwrap();
        assert_eq!(trade.sold, micros(399_600, 0, 0));
        // Half as much, split over the three that are below their cap.
        let third = amount("0.0666");
        let PerResource {
            stone, metal, food, ..
        } = trade.bought;
        assert_eq!([stone, metal, food], [third; 3]);
        game.advance(10);
        assert!(game.stock().metal > amount("0.06"));
        assert!(game.stock().timber > amount("100.1"));

        // Waiting for something that only the market brings, and not yet.
        #[cfg(feature = "dev")]
        {
            let quarry = build(WEST, "quarry");
            let mut game = game.clone();
            let data = Arc::make_mut(&mut game.data);
            data.buildings.get_mut("quarry").unwrap().terrain = vec!["plains".to_owned()];
            let table = &mut data.tables.buildings.get_mut("quarry").unwrap().build;
            table.metal = vec![100_000; table.metal.len()];
            game.state.run.owned.insert(WEST);
            game.state.run.stock = units(99, 50);
            assert_eq!(game.view().trade, None);
            game.advance_until(&quarry, 1000).unwrap();
        }

        // Nothing is sold if nothing needs it, or without income.
        game.state.run.stock = same(150);
        assert_eq!(game.view().trade, None);
        game.state.run.stock = units(300, 50);
        assert_eq!(game.view().trade, None);

        // Never below the cap.
        game.state.run.stock = micros(100_000_001, 50_000_000, 0);
        game.advance(1);
        assert!(game.stock().timber >= amount("100"));
    }

    #[test]
    fn upgrades_change_prices_boosts_room_and_the_start() {
        use crate::{Effect, ForBuilding};
        let mut data = GameData::clone(&game(units(0, 0)).data);
        let level = data.economy.core_levels[0].clone();
        data.economy.core_levels = vec![level; 2];
        data.economy.core_levels[1].cost = units(200, 100);
        let of = |building: &str, percent| ForBuilding {
            building: building.to_owned(),
            percent,
        };
        let effects = [
            Effect::Discount(of("quarry", 50)),
            Effect::ClaimDiscount(50),
            Effect::CoreDiscount(50),
            Effect::Boost(of("lumber_mill", 10)),
            Effect::CoreWarehouse("warehouse".to_owned()),
            Effect::CoreWarehouseLevels(1),
            Effect::Faith(50),
        ];
        let before = Game::new(data.clone(), "test", 1).unwrap();
        let half = |cost: PerResource<Amount>| cost.map(|amount| percent_of(amount, 50));
        for (index, effect) in effects.into_iter().enumerate() {
            let mut upgrade = data.upgrades["more_stone"].clone();
            upgrade.effect = effect;
            data.upgrades.insert(format!("new_{index}"), upgrade);
        }
        let mut meta = Meta::default();
        for index in 0..7 {
            meta.upgrades.insert(format!("new_{index}"), 1);
        }
        let map = before.state.run.map.clone();
        let mut game = Game::on_map(data.into(), "test", 1, map, BTreeSet::new(), meta);

        assert_eq!(game.build_cost("quarry"), half(before.build_cost("quarry")));
        assert_eq!(game.build_cost("mine"), before.build_cost("mine"));
        assert_eq!(game.claim_cost(), before.claim_cost().map(half));
        // 100, and a warehouse of level 2.
        assert_eq!(game.cap().timber, same(296).timber);
        assert_eq!(game.view().core.upgrade_cost, Some(units(100, 50)));
        let place = |building: &str| Placed {
            building: building.to_owned(),
            level: 2,
        };
        game.state.run.buildings.insert(EAST, place("lumberjack"));
        let mill = Hex { q: 1, r: -1 };
        game.state.run.buildings.insert(mill, place("lumber_mill"));
        // 25% and 10% for each of the two levels.
        assert_eq!(game.boost(EAST, "lumberjack"), 70);
        game.state.run.buildings.insert(WEST, place("church"));
        let rate = game.data.buildings["church"].faith_per_second.unwrap();
        assert_eq!(game.faith_per_tick(), per_tick(rate, 2, 50));
    }

    #[test]
    fn upgrades_can_make_prices_grow_more_slowly() {
        let amount = |text| Amount::parse(text).unwrap();
        let price = units(225, 0);
        // 100 × 1.5 × 1.5, and then 100 × 1.4 × 1.4.
        let slower = grown_slower(&price, amount("1.5"), 20, 2);
        assert_eq!(slower, units(196, 0));
        assert_eq!(grown_slower(&price, amount("1.5"), 20, 0), price);
        assert_eq!(grown_slower(&price, amount("1.5"), 0, 2), price);

        let mut game = settled();
        rich(&mut game);
        let first = game.build_cost("quarry");
        game.dispatch(build(EAST, "lumberjack")).unwrap();
        // A tile that isn't yours, so that there is something to claim.
        game.state.run.owned.remove(&WEST);
        let (land, level, church) = (
            game.claim_cost().unwrap(),
            game.level_cost("lumberjack", 1).unwrap(),
            game.level_cost("church", 1).unwrap(),
        );
        let second = game.build_cost("lumberjack");
        game.bonuses.copy_growth.insert("lumberjack".to_owned(), 50);
        game.bonuses.claim_growth = 50;
        game.bonuses.level_growth = 50;
        assert!(game.build_cost("lumberjack").timber < second.timber);
        assert!(game.claim_cost().unwrap().timber < land.timber);
        assert!(game.level_cost("lumberjack", 1).unwrap().timber < level.timber);
        // The first one of each kind costs the same.
        assert_eq!(game.build_cost("quarry"), first);
        assert!(game.level_cost("church", 1).unwrap().timber < church.timber);
        // Metal is only needed from level 3 on, so that price hasn't grown yet.
        let metal = |game: &Game, level| game.level_cost("warehouse", level).unwrap().metal;
        assert_eq!(metal(&game, 2), amount("10"));
        let slower = metal(&game, 3);
        game.bonuses.level_growth = 0;
        assert_eq!(metal(&game, 2), amount("10"));
        assert!(slower > amount("10") && slower < metal(&game, 3));
        // A price beyond the end of its table doesn't fall again.
        assert_eq!(
            grown_slower(&same(1).map(|_| Amount::MAX), amount("1.5"), 20, 9).timber,
            Amount::MAX
        );
    }

    /// Like `game`, but land 2 tiles away needs core level 2.
    fn small_core() -> Game {
        let mut data = GameData::clone(&game(units(0, 0)).data);
        let level = |cost, claim_distance, income, relics| CoreLevel {
            cost,
            claim_distance,
            income,
            relics,
            warehouse_level: None,
        };
        data.economy.core_levels = vec![
            level(units(0, 0), 1, 0, 0),
            level(units(50, 10), 2, 10, 1),
            level(units(70, 30), 3, 50, 3),
        ];
        let mut game = Game::new(data, "test", 1).unwrap();
        rich(&mut game);
        game
    }

    #[test]
    fn the_core_level_limits_how_far_you_can_claim() {
        let mut game = small_core();
        let upgrade = Action::Upgrade { tile: Hex::CENTRE };
        game.dispatch(Action::Claim { tile: EAST }).unwrap();
        let too_far = Reason::TooFar { core_level: 2 };
        assert_rejected(&mut game, FAR_EAST, too_far);
        let diff = game.dispatch(upgrade.clone()).unwrap();
        assert_eq!((diff.core.level, diff.core.claim_distance), (2, 2));
        let diff = game.dispatch(Action::Claim { tile: FAR_EAST }).unwrap();
        assert!(diff.tiles[&FAR_EAST].owned);
        let tile = Hex { q: 3, r: 0 };
        assert_rejected(&mut game, tile, Reason::TooFar { core_level: 3 });
        game.dispatch(upgrade).unwrap();
        game.dispatch(Action::Claim { tile }).unwrap();
    }

    #[test]
    fn core_levels_cost_and_give_income_and_relics() {
        let mut game = small_core();
        let upgrade = Action::Upgrade { tile: Hex::CENTRE };
        game.state.run.stock = units(49, 10);
        let missing = units(1, 0);
        assert_refused(&mut game, upgrade.clone(), Reason::CannotAfford { missing });

        game.state.run.stock = units(120, 40);
        let preview = game.preview(&upgrade).unwrap();
        assert_eq!(preview.cost, units(50, 10));
        assert_eq!((preview.before.relics, preview.after.relics), (0, 1));
        assert_eq!(preview.after.claim_distance, 2);
        // The core makes 1 timber and 0.5 stone per second at level 1.
        let income = micros(1_100_000, 550_000, 0);
        assert_eq!(preview.after.income_per_second, income);

        game.dispatch(upgrade.clone()).unwrap();
        let diff = game.dispatch(upgrade.clone()).unwrap();
        assert_eq!(diff.stock, units(0, 0));
        // Each level replaces the one before.
        assert_eq!(diff.income_per_second, micros(1_500_000, 750_000, 0));
        assert_eq!(diff.relics.from_core, 3);
        assert_eq!(diff.core.upgrade_cost, None);
        assert_eq!(game.preview(&upgrade), None);
        assert_refused(&mut game, upgrade, Reason::MaxLevel);

        let loaded = Game::load(game.data.clone(), &game.save()).unwrap();
        assert_eq!(loaded.view(), game.view());
        assert_eq!(game.dispatch(Action::SetSail).unwrap().relics.owned, 3);
        let diff = game.dispatch(start_run()).unwrap();
        assert_eq!((diff.core.level, diff.relics.from_core), (1, 0));
    }

    #[test]
    fn upgrades_add_up() {
        let mut game = settled();
        game.state.run.stock = units(0, 0);
        game.set_upgrade("more_timber".to_owned(), 10);
        game.set_upgrade("much_more_timber".to_owned(), 5);
        // 100% + 10 × 15% + 5 × 100%
        assert_eq!(game.view().income_per_second.timber.micros(), 7_500_000);

        rich(&mut game);
        game.dispatch(build(WEST, "warehouse")).unwrap();
        game.set_upgrade("more_storage".to_owned(), 2);
        // 100 + 80 × 140%
        assert_eq!(game.view().cap, stored(212));

        let before = game.view().build_costs;
        game.set_upgrade("cheaper_churches".to_owned(), 3);
        let after = game.view().build_costs;
        assert_eq!(before["church"].timber.micros(), 150_000_000);
        // Each level takes 10% off the rest: 90%, 81% and 73% are left.
        assert_eq!(after["church"].timber.micros(), 109_500_000);
        assert_eq!(after["quarry"], before["quarry"]);
        game.dispatch(build(SOUTH, "church")).unwrap();
        game.set_upgrade("more_relics".to_owned(), 2);
        assert_eq!(game.view().relics.from_churches, 3);
    }

    #[test]
    fn upgrades_change_how_a_run_starts() {
        let data = GameData::clone(&game(units(0, 0)).data);
        let map = generate(&data.maps["first"], 1);
        let meta = Meta {
            upgrades: ["supplies", "free_claims", "longer_sight"]
                .map(|id| (id.to_owned(), 1))
                .into(),
            ..Meta::default()
        };
        let mut game = Game::on_map(data.into(), "first", 1, map, BTreeSet::new(), meta);
        assert_eq!(*game.stock(), units(70, 35));
        // Two steps instead of one.
        assert_eq!(game.tiles().len(), 19);
        assert_eq!(game.claim_cost(), Some(units(0, 0)));
        let diff = game.dispatch(Action::Claim { tile: EAST }).unwrap();
        assert_eq!(diff.stock, units(70, 35));
        // The free one doesn't make the next one more expensive.
        assert_eq!(diff.claim_cost, Some(units(40, 20)));
    }

    #[test]
    fn every_run_starts_with_some_land() {
        let mut data = GameData::clone(&game(units(0, 0)).data);
        data.maps.get_mut("test").unwrap().start = [EAST, SOUTH].into();
        let mut game = Game::new(data, "test", 1).unwrap();
        for _ in 0..2 {
            let tiles = game.tiles();
            assert_eq!(tiles.values().filter(|t| t.owned).count(), 3);
            assert!(tiles.contains_key(&FAR_EAST));
            // It doesn't count as claimed.
            assert_eq!(game.claim_cost(), Some(units(40, 20)));

            game.advance(500);
            game.dispatch(Action::Claim { tile: WEST }).unwrap();
            assert_eq!(game.claim_cost(), game.data.tables.claim.entry(1));
            let loaded = Game::load(game.data.clone(), &game.save()).unwrap();
            assert_eq!(loaded.view(), game.view());
            // Also after a change to the map's data.
            let mut changed = GameData::clone(&game.data);
            changed.maps.get_mut("test").unwrap().start.clear();
            let replay = game.replay();
            assert!(replay.matches(&replay.play(changed).unwrap()));

            game.dispatch(Action::SetSail).unwrap();
            game.dispatch(start_run()).unwrap();
        }
    }

    #[test]
    fn upgrades_unlock_buildings_and_terrain() {
        let mut game = settled();
        game.set_upgrade("smelter".to_owned(), 0);
        let locked = |upgrade: &str| Reason::Locked {
            upgrade: upgrade.to_owned(),
        };
        assert_refused(&mut game, build(WEST, "smelter"), locked("smelter"));
        let planting = locked("tree_planting");
        assert_refused(&mut game, build(WEST, "lumberjack"), planting);
        let fits = game.shrine().fits;
        let needs = |terrain: &str, building: &str| {
            let mut fits = fits[terrain].iter();
            fits.find(|f| f.building == building)
                .map(|f| f.needs.as_deref())
        };
        assert_eq!(needs("plains", "smelter"), Some(Some("smelter")));
        assert_eq!(needs("plains", "warehouse"), Some(None));
        assert_eq!(needs("mountain", "quarry"), Some(Some("mountain_quarry")));
        assert_eq!(needs("mountain", "mine"), None);

        game.set_upgrade("smelter".to_owned(), 1);
        game.set_upgrade("tree_planting".to_owned(), 1);
        game.dispatch(build(WEST, "smelter")).unwrap();
        game.dispatch(build(SOUTH, "lumberjack")).unwrap();
    }

    #[test]
    fn upgrades_stay_hidden_behind_the_one_before() {
        let mut game = settled();
        let visible = |game: &Game| -> Vec<String> { game.shrine().upgrades.into_keys().collect() };
        let start = visible(&game);
        assert!(start.contains(&"more_stone".to_owned()));
        assert!(!start.contains(&"mountain_quarry".to_owned()));

        game.state.meta.relics = 1;
        let next = |game: &Game| game.shrine().upgrades["more_stone"].clone();
        // During a run you can see what you could buy, but not buy it.
        assert!(next(&game).affordable);
        assert_eq!(next(&game).problem, Some(Reason::RunNotEnded));
        game.dispatch(Action::SetSail).unwrap();
        assert_eq!(next(&game).problem, None);
        game.dispatch(buy("more_stone")).unwrap();
        assert!(!next(&game).affordable);
        let stone = |percent| {
            Some(crate::Effect::Income(PerResource {
                stone: percent,
                ..PerResource::default()
            }))
        };
        assert_eq!((next(&game).now, next(&game).next), (stone(15), stone(30)));

        let new = visible(&game);
        let new: Vec<_> = new.iter().filter(|id| !start.contains(id)).collect();
        assert_eq!(new, ["mountain_quarry", "much_more_stone"]);
    }

    /// Plains, where the castle reaches one step and each one more doubles the
    /// price.
    fn game_with_far_land() -> Game {
        let mut game = game(same(1_000_000));
        let economy = &mut Arc::make_mut(&mut game.data).economy;
        economy.distance_growth = Some(units(2, 0).timber);
        economy.core_levels[0].claim_distance = 1;
        game
    }

    #[test]
    fn far_land_costs_more_with_each_step() {
        let mut game = game_with_far_land();
        let near = game.claim_cost_of(EAST, 0).unwrap();
        assert_eq!(game.claim_cost_of(FAR_EAST, 0), Some(near.plus(&near)));
        // The price of the first claim after one more.
        let next = game.claim_cost_of(SOUTH, 1).unwrap();
        assert_eq!(
            game.dispatch(Action::Claim { tile: EAST })
                .unwrap()
                .claim_cost,
            Some(next.clone())
        );

        let before = game.stock().clone();
        let claim = Action::Claim { tile: FAR_EAST };
        let cost = game.preview(&claim).unwrap().cost;
        assert_eq!(cost, next.plus(&next));
        game.dispatch(claim).unwrap();
        assert_eq!(*game.stock(), before.minus(&cost));
    }

    #[test]
    fn a_watchtower_makes_land_near_it_one_step_nearer() {
        let mut game = game_with_far_land();
        let near = game.claim_cost_of(FAR_EAST, 0).unwrap();
        let data = Arc::make_mut(&mut game.data);
        data.buildings.get_mut("warehouse").unwrap().watchtower = Some(crate::Watchtower {
            near: 1,
            farther: 1,
        });
        game.dispatch(Action::Claim { tile: EAST }).unwrap();
        game.dispatch(build(EAST, "warehouse")).unwrap();
        let west = Hex { q: -2, r: 0 };
        let [here, there] = [FAR_EAST, west].map(|tile| game.claim_cost_of(tile, 0).unwrap());
        assert_eq!(here.plus(&here), there);
        assert!(here.timber < near.timber);
    }

    #[test]
    fn free_claims_come_first_and_only_near_the_castle() {
        let mut game = game_with_far_land();
        Arc::make_mut(&mut game.data).economy.free_claims_within = Some(1);
        game.bonuses.free_claims = 2;
        let free = PerResource::default();
        let price = |game: &Game, tile| game.claim_cost_of(tile, 0).unwrap();
        assert_eq!(price(&game, EAST), free);
        assert_ne!(price(&game, FAR_EAST), free);
        // The third one costs something.
        assert_eq!(game.claim_cost_of(SOUTH, 1), Some(free.clone()));
        assert_ne!(game.claim_cost_of(SOUTH, 2), Some(free));

        game.dispatch(Action::Claim { tile: EAST }).unwrap();
        let first = Reason::FreeLandFirst { left: 1, within: 1 };
        assert_rejected(&mut game, FAR_EAST, first);
        game.dispatch(Action::Claim { tile: SOUTH }).unwrap();
        game.dispatch(Action::Claim { tile: FAR_EAST }).unwrap();
    }

    #[test]
    fn free_claims_without_land_for_them_block_nothing() {
        let mut game = game_with_far_land();
        Arc::make_mut(&mut game.data).economy.free_claims_within = Some(1);
        for tile in Hex::CENTRE.neighbours() {
            game.dispatch(Action::Claim { tile }).unwrap();
        }
        game.bonuses.free_claims = 9;
        game.dispatch(Action::Claim { tile: FAR_EAST }).unwrap();
    }

    #[test]
    fn every_run_is_on_the_next_island_and_starts_in_the_dark() {
        let mut data = test_data();
        data.maps.get_mut("first").unwrap().later_seeds = vec![5, 6];
        let mut game = Game::new(data, "first", 1).unwrap();
        let mut maps = BTreeSet::new();
        for seed in [1, 5, 6, 5] {
            assert_eq!(game.seed(), seed);
            maps.insert(game.state.run.map.clone());
            // Only what you see from the castle.
            assert_eq!(game.tiles().len(), 7);
            game.dispatch(Action::Claim { tile: EAST })
                .unwrap_or_else(|_| {
                    game.advance(1000);
                    game.dispatch(Action::Claim { tile: EAST }).unwrap()
                });
            assert!(game.tiles().len() > 7);
            game.state.meta.relics = 1;
            game.dispatch(Action::SetSail).unwrap();
            let map = "first".to_owned();
            game.dispatch(Action::StartRun { map }).unwrap();
        }
        assert_eq!(maps.len(), 3);
    }

    #[test]
    fn peaks_are_worth_nothing_before_their_upgrade() {
        let mut game = game(same(1_000_000));
        let data = Arc::make_mut(&mut game.data);
        let mut peaks = data.terrain["water"].clone();
        peaks.blocked = true;
        data.terrain.insert("peaks".to_owned(), peaks);
        // A building that has to be unlocked.
        let pass = data.buildings.get_mut("lumber_mill").unwrap();
        pass.terrain = vec!["peaks".to_owned()];
        (pass.bridge, pass.boosts) = (true, None);
        game.state.run.map.insert(EAST, "peaks".to_owned());
        let upgrade = "lumber_mill".to_owned();
        let locked = Reason::Locked {
            upgrade: upgrade.clone(),
        };
        assert_rejected(&mut game, EAST, locked);
        game.state.meta.upgrades.insert(upgrade, 1);
        game.dispatch(Action::Claim { tile: EAST }).unwrap();
    }

    #[test]
    fn a_new_run_can_start_after_its_map_was_renamed() {
        let mut game = settled();
        assert_eq!(game.shrine().next_map, "test");
        Arc::make_mut(&mut game.data).maps.remove("test");
        game.dispatch(Action::SetSail).unwrap();
        let map = game.shrine().next_map;
        assert_eq!(map, "first");
        game.dispatch(Action::StartRun { map }).unwrap();
        assert_eq!(game.map_id(), "first");
    }
}
