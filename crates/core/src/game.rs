//! Game state and the actions that change it.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::income::{per_second, per_tick, soft_cap};
use crate::{Amount, GameData, Hex, Map, PerResource, Step, generate};

#[derive(Clone, Debug)]
pub struct Game {
    data: GameData,
    state: State,
}

/// Everything that a save contains.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct State {
    pub(crate) meta: Meta,
    pub(crate) run: Run,
}

/// Kept after a reset.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Meta {
    /// By map id.
    pub(crate) revealed: BTreeMap<String, BTreeSet<Hex>>,
    /// Whether dev cheats were ever used. Left out of normal saves.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) cheated: bool,
}

/// Cleared by a reset.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Run {
    pub(crate) map_id: String,
    pub(crate) seed: u32,
    /// Saved in full, so that changing `maps.toml` can't break old saves.
    pub(crate) map: Map,
    pub(crate) tick: u64,
    /// Includes the core.
    pub(crate) owned: BTreeSet<Hex>,
    pub(crate) buildings: BTreeMap<Hex, Placed>,
    pub(crate) stock: PerResource<Amount>,
    /// Income actually received.
    pub(crate) total_produced: PerResource<Amount>,
    /// Every action so far, so that any save can be replayed.
    pub(crate) steps: Vec<Step>,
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
    Upgrade {
        tile: Hex,
    },
    /// Leaves the tile empty. Free, but nothing is refunded.
    Destroy {
        tile: Hex,
    },
    #[cfg(feature = "dev")]
    Cheat {
        cheat: crate::Cheat,
    },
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
    /// The terrain can't be claimed.
    Blocked,
    /// The core can't be built on, upgraded or destroyed.
    IsCore,
    UnknownBuilding,
    HasBuilding,
    NoBuilding,
    WrongTerrain,
    MaxLevel,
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
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct BuildingView {
    pub building: String,
    pub level: u16,
    /// Extra income from neighbours, in percent.
    pub boost: u32,
    /// `None` at the highest level.
    pub upgrade_cost: Option<PerResource<Amount>>,
}

/// New values for whatever may have changed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Diff {
    pub tick: u64,
    pub stock: PerResource<Amount>,
    pub cap: PerResource<Amount>,
    /// At this moment, after the soft cap.
    pub income_per_second: PerResource<Amount>,
    /// `None` when there is nothing left to claim.
    pub claim_cost: Option<PerResource<Amount>>,
    /// Cost of a new building, by building id.
    pub build_costs: BTreeMap<String, PerResource<Amount>>,
    pub tiles: BTreeMap<Hex, TileView>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnknownMap(pub String);

impl fmt::Display for UnknownMap {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "there is no map called `{}`", self.0)
    }
}

impl std::error::Error for UnknownMap {}

impl Game {
    /// Pass the seed from `maps.toml` for the normal layout.
    pub fn new(data: GameData, map_id: &str, seed: u32) -> Result<Game, UnknownMap> {
        let spec = data
            .maps
            .get(map_id)
            .ok_or_else(|| UnknownMap(map_id.to_owned()))?;
        let map = generate(spec, seed);
        Ok(Game::on_map(data, map_id, seed, map))
    }

    /// Starts a run on an existing layout, which must fit `data`.
    pub(crate) fn on_map(data: GameData, map_id: &str, seed: u32, map: Map) -> Game {
        let state = State {
            meta: Meta {
                revealed: BTreeMap::new(),
                cheated: false,
            },
            run: Run {
                map_id: map_id.to_owned(),
                seed,
                map,
                tick: 0,
                owned: BTreeSet::new(),
                buildings: BTreeMap::new(),
                stock: data.economy.starting_stock.clone(),
                total_produced: PerResource::default(),
                steps: Vec::new(),
            },
        };
        let mut game = Game { data, state };
        game.take(Hex::CENTRE);
        game
    }

    /// `state` must have been checked against `data`.
    pub(crate) fn from_state(data: GameData, state: State) -> Game {
        Game { data, state }
    }

    pub(crate) fn state(&self) -> &State {
        &self.state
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
        let revealed = self.state.meta.revealed.get(&self.state.run.map_id);
        self.tile_views(revealed.into_iter().flatten().copied())
    }

    /// Cost of the next claim, or `None` when only blocked tiles are left.
    pub fn claim_cost(&self) -> Option<PerResource<Amount>> {
        let mut unowned = self
            .state
            .run
            .map
            .keys()
            .filter(|t| !self.state.run.owned.contains(t));
        if unowned.all(|&tile| self.is_blocked(tile)) {
            return None;
        }
        // The core wasn't claimed.
        self.data.tables.claim.entry(self.state.run.owned.len() - 1)
    }

    /// Cost of a new building. `building` must exist in the data.
    fn build_cost(&self, building: &str) -> PerResource<Amount> {
        let placed = self.state.run.buildings.values();
        let count = placed.filter(|p| p.building == building).count();
        self.data.tables.buildings[building]
            .build
            .entry(count)
            .expect("the table is as long as the largest map")
    }

    /// The whole view: what a diff would be if everything had changed.
    pub fn view(&self) -> Diff {
        let revealed = self.state.meta.revealed.get(&self.state.run.map_id);
        self.diff(revealed.into_iter().flatten().copied())
    }

    /// Whether an action is possible now, and if so, what it costs.
    pub fn check(&self, action: &Action) -> Result<PerResource<Amount>, Reason> {
        let cost = self.price(action)?;
        match self.state.run.stock.missing(&cost) {
            Some(missing) => Err(Reason::CannotAfford { missing }),
            None => Ok(cost),
        }
    }

    /// What an action costs, whether or not that is affordable. Fails if it
    /// isn't possible for any other reason.
    pub(crate) fn price(&self, action: &Action) -> Result<PerResource<Amount>, Reason> {
        match action {
            Action::Claim { tile } => self.claim_price(*tile),
            Action::Build { tile, building } => self.build_price(*tile, building),
            Action::Upgrade { tile } => self.upgrade_price(*tile),
            Action::Destroy { tile } => self.destroy_price(*tile),
            #[cfg(feature = "dev")]
            Action::Cheat { cheat } => self.check_cheat(cheat).map(|()| PerResource::default()),
        }
    }

    /// Does the action, or changes nothing and says why.
    pub fn dispatch(&mut self, action: Action) -> Result<Diff, Reason> {
        let cost = self.check(&action)?;
        self.state.run.steps.push(Step {
            tick: self.state.run.tick,
            action: action.clone(),
        });
        self.state.run.stock = self.state.run.stock.minus(&cost);
        let changed = self.apply(action);
        Ok(self.diff(changed))
    }

    /// Does an action that has been checked and paid for. Returns the tiles
    /// that may have changed.
    fn apply(&mut self, action: Action) -> Vec<Hex> {
        match action {
            Action::Claim { tile } => self.take(tile),
            Action::Build { tile, building } => {
                let placed = Placed { building, level: 1 };
                self.state.run.buildings.insert(tile, placed);
                self.with_neighbours(tile)
            }
            Action::Upgrade { tile } => {
                if let Some(placed) = self.state.run.buildings.get_mut(&tile) {
                    placed.level += 1;
                }
                self.with_neighbours(tile)
            }
            Action::Destroy { tile } => {
                self.state.run.buildings.remove(&tile);
                self.with_neighbours(tile)
            }
            #[cfg(feature = "dev")]
            Action::Cheat { cheat } => self.apply_cheat(cheat),
        }
    }

    #[cfg(feature = "dev")]
    fn apply_cheat(&mut self, cheat: crate::Cheat) -> Vec<Hex> {
        use crate::Cheat;
        self.state.meta.cheated = true;
        match cheat {
            Cheat::Free { action } => self.apply(*action),
            Cheat::SetStock { stock } => {
                self.state.run.stock = stock;
                Vec::new()
            }
            Cheat::Fill { caps } => {
                let fill = |cap| crate::income::times(cap, caps);
                self.state.run.stock = self.cap().map(fill);
                Vec::new()
            }
            Cheat::RevealAll => {
                let all: Vec<Hex> = self.state.run.map.keys().copied().collect();
                let map_id = self.state.run.map_id.clone();
                let revealed = self.state.meta.revealed.entry(map_id).or_default();
                revealed.extend(&all);
                all
            }
            Cheat::Own { tile } => self.take(tile),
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

    /// Lets time pass, one tick at a time. A tick's income depends on the
    /// stock at its start.
    pub fn advance(&mut self, ticks: u32) -> Diff {
        self.pass_time(ticks);
        self.diff([])
    }

    pub(crate) fn pass_time(&mut self, ticks: u32) {
        // Only actions change these.
        let income = self.full_income();
        let cap = self.cap();
        for _ in 0..ticks {
            let stock = &self.state.run.stock;
            let received = after_soft_cap(&income, stock, &cap);
            self.state.run.stock = stock.plus(&received);
            self.state.run.total_produced = self.state.run.total_produced.plus(&received);
        }
        self.state.run.tick = self.state.run.tick.saturating_add(u64::from(ticks));
    }

    #[cfg(feature = "dev")]
    pub(crate) fn data(&self) -> &GameData {
        &self.data
    }

    #[cfg(feature = "dev")]
    pub(crate) fn full_income_per_second(&self) -> PerResource<Amount> {
        self.full_income().map(per_second)
    }

    fn claim_price(&self, tile: Hex) -> Result<PerResource<Amount>, Reason> {
        if !self.is_revealed(tile) {
            return Err(Reason::Hidden);
        }
        if self.state.run.owned.contains(&tile) {
            return Err(Reason::AlreadyOwned);
        }
        if self.is_blocked(tile) {
            return Err(Reason::Blocked);
        }
        if !tile
            .neighbours()
            .iter()
            .any(|n| self.state.run.owned.contains(n))
        {
            return Err(Reason::NotAdjacent);
        }
        let cost = self
            .claim_cost()
            .expect("an unowned tile exists, and the data has a cost for every tile");
        Ok(cost)
    }

    fn build_price(&self, tile: Hex, building: &str) -> Result<PerResource<Amount>, Reason> {
        if self.placed(tile)?.is_some() {
            return Err(Reason::HasBuilding);
        }
        self.check_fits(tile, building)?;
        Ok(self.build_cost(building))
    }

    fn upgrade_price(&self, tile: Hex) -> Result<PerResource<Amount>, Reason> {
        let placed = self.placed(tile)?.ok_or(Reason::NoBuilding)?;
        self.upgrade_cost(placed).ok_or(Reason::MaxLevel)
    }

    fn destroy_price(&self, tile: Hex) -> Result<PerResource<Amount>, Reason> {
        self.placed(tile)?.ok_or(Reason::NoBuilding)?;
        Ok(PerResource::default())
    }

    /// The building on an owned tile, if any.
    fn placed(&self, tile: Hex) -> Result<Option<&Placed>, Reason> {
        if !self.state.run.owned.contains(&tile) {
            return Err(Reason::NotOwned);
        }
        if tile == Hex::CENTRE {
            return Err(Reason::IsCore);
        }
        Ok(self.state.run.buildings.get(&tile))
    }

    fn check_fits(&self, tile: Hex, building: &str) -> Result<(), Reason> {
        let building = self.data.buildings.get(building);
        let terrain = &building.ok_or(Reason::UnknownBuilding)?.terrain;
        if terrain.contains(&self.state.run.map[&tile]) {
            Ok(())
        } else {
            Err(Reason::WrongTerrain)
        }
    }

    /// `None` at the highest level.
    fn upgrade_cost(&self, placed: &Placed) -> Option<PerResource<Amount>> {
        self.data.tables.buildings[&placed.building]
            .upgrade
            .entry(placed.level.into())
    }

    /// How much of each resource fits before the soft cap sets in, rounded
    /// down to a whole number of units.
    fn cap(&self) -> PerResource<Amount> {
        let base = self.data.economy.base_cap;
        let mut cap = PerResource::default().map(|_| base);
        for placed in self.state.run.buildings.values() {
            if let Some(table) = &self.data.tables.buildings[&placed.building].capacity {
                let levels = 0..usize::from(placed.level);
                for added in levels.filter_map(|level| table.entry(level)) {
                    cap = cap.plus(&added);
                }
            }
        }
        cap.map(Amount::whole_units)
    }

    /// Income per tick before the soft cap.
    fn full_income(&self) -> PerResource<Amount> {
        let core = &self.data.economy.core_income_per_second;
        let mut income = core.map(|rate| per_tick(rate, 1, 0));
        for (&tile, placed) in &self.state.run.buildings {
            if let Some(rates) = &self.data.buildings[&placed.building].produces_per_second {
                let boost = self.boost(tile, &placed.building);
                income = income.plus(&rates.map(|rate| per_tick(rate, placed.level, boost)));
            }
        }
        income
    }

    /// Percent that the neighbours add to the income of `building` on `tile`.
    fn boost(&self, tile: Hex, building: &str) -> u32 {
        let neighbours = tile.neighbours();
        let placed = neighbours
            .iter()
            .filter_map(|n| self.state.run.buildings.get(n));
        placed
            .filter_map(|p| {
                let boost = self.data.buildings[&p.building].boosts.as_ref()?;
                (boost.building == building).then(|| u32::from(boost.percent) * u32::from(p.level))
            })
            .sum()
    }

    /// The tiles that a building on `tile` can affect.
    fn with_neighbours(&self, tile: Hex) -> Vec<Hex> {
        let near = tile.neighbours().into_iter();
        near.filter(|n| self.state.run.owned.contains(n))
            .chain([tile])
            .collect()
    }

    fn is_blocked(&self, tile: Hex) -> bool {
        self.data.terrain[&self.state.run.map[&tile]].blocked
    }

    fn is_revealed(&self, tile: Hex) -> bool {
        self.state
            .meta
            .revealed
            .get(&self.state.run.map_id)
            .is_some_and(|tiles| tiles.contains(&tile))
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
        let revealed = self
            .state
            .meta
            .revealed
            .entry(self.state.run.map_id.clone())
            .or_default();
        let mut changed = Vec::new();
        let sight = self.data.economy.sight;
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
        let income = after_soft_cap(&self.full_income(), &self.state.run.stock, &cap);
        let buildings = self.data.buildings.keys();
        Diff {
            tick: self.state.run.tick,
            stock: self.state.run.stock.clone(),
            cap,
            income_per_second: income.map(per_second),
            claim_cost: self.claim_cost(),
            build_costs: buildings
                .map(|id| (id.clone(), self.build_cost(id)))
                .collect(),
            tiles: self.tile_views(changed),
        }
    }

    fn tile_views(&self, tiles: impl IntoIterator<Item = Hex>) -> BTreeMap<Hex, TileView> {
        tiles
            .into_iter()
            .map(|tile| {
                let placed = self.state.run.buildings.get(&tile);
                let view = TileView {
                    terrain: self.state.run.map[&tile].clone(),
                    owned: self.state.run.owned.contains(&tile),
                    building: placed.map(|placed| BuildingView {
                        building: placed.building.clone(),
                        level: placed.level,
                        boost: self.boost(tile, &placed.building),
                        upgrade_cost: self.upgrade_cost(placed),
                    }),
                };
                (tile, view)
            })
            .collect()
    }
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
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::DataFiles;

    const EAST: Hex = Hex { q: 1, r: 0 };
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
            metal: Amount::ZERO,
        }
    }

    /// The frozen copy, so that balance changes don't break the tests.
    pub(crate) fn test_data() -> GameData {
        GameData::parse(DataFiles {
            economy: include_str!("../tests/golden/data/economy.toml"),
            terrain: include_str!("../tests/golden/data/terrain.toml"),
            buildings: include_str!("../tests/golden/data/buildings.toml"),
            maps: include_str!("../tests/golden/data/maps.toml"),
            costs: include_str!("../tests/golden/data/costs.toml"),
            tables: include_str!("../tests/golden/data/tables.toml"),
        })
        .unwrap()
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
        let before = game.state.clone();
        assert_eq!(game.dispatch(Action::Claim { tile }), Err(reason));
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
    fn unknown_map_is_an_error() {
        let data = game(units(0, 0)).data;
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
        for (tile, terrain) in &mut game.state.run.map {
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
        }
        .map_micros()
    }

    impl PerResource<i64> {
        fn map_micros(self) -> PerResource<Amount> {
            PerResource {
                timber: Amount::from_micros(self.timber).unwrap(),
                stone: Amount::from_micros(self.stone).unwrap(),
                metal: Amount::from_micros(self.metal).unwrap(),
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
        assert_eq!(diff.cap, same(180));
        let diff = game.dispatch(Action::Upgrade { tile: WEST }).unwrap();
        assert_eq!(diff.cap, same(296));
        let next = diff.tiles[&WEST].building.clone().unwrap().upgrade_cost;
        assert_eq!(next, Some(micros(37_845_000, 25_230_000, 10_000_000)));
        // 296 + 168.2, rounded down.
        let diff = game.dispatch(Action::Upgrade { tile: WEST }).unwrap();
        assert_eq!(diff.cap, same(464));
    }

    #[test]
    fn production_buildings_store_only_what_they_make() {
        let mut game = settled();
        let tables = &mut game.data.tables.buildings;
        tables.get_mut("lumberjack").unwrap().capacity = Some(PerResource {
            timber: vec![8_000_000, 11_600_000],
            stone: vec![0, 0],
            metal: vec![0, 0],
        });
        let diff = game.dispatch(build(EAST, "lumberjack")).unwrap();
        assert_eq!(diff.cap, micros(108_000_000, 100_000_000, 100_000_000));
        // 100 + 8 + 11.6, rounded down.
        let diff = game.dispatch(Action::Upgrade { tile: EAST }).unwrap();
        assert_eq!(diff.cap, micros(119_000_000, 100_000_000, 100_000_000));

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
        let mut data = game(units(0, 0)).data;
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
}
