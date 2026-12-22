//! Game state and the actions that change it.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use crate::income::{per_second, per_tick, soft_cap};
use crate::{Amount, GameData, Hex, Map, PerResource, generate};

#[derive(Clone, Debug)]
pub struct Game {
    data: GameData,
    /// Follows from the run's map and seed, so it isn't part of the state.
    map: Map,
    meta: Meta,
    run: Run,
}

/// Kept after a reset.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Meta {
    /// By map id.
    revealed: BTreeMap<String, BTreeSet<Hex>>,
}

/// Cleared by a reset.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Run {
    map: String,
    seed: u32,
    tick: u64,
    /// Includes the core.
    owned: BTreeSet<Hex>,
    buildings: BTreeMap<Hex, Placed>,
    stock: PerResource<Amount>,
    /// Income actually received.
    total_produced: PerResource<Amount>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Placed {
    building: String,
    level: u16,
    /// Everything paid for it, which decides the refund.
    spent: PerResource<Amount>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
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
    /// Swaps a building for a new one at level 1, with half of the old one's
    /// cost refunded.
    Replace {
        tile: Hex,
        building: String,
    },
}

/// Why an action isn't possible.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reason {
    /// Also given for positions outside the map, so it doesn't leak the edge.
    Hidden,
    AlreadyOwned,
    NotOwned,
    NotAdjacent,
    /// The terrain can't be claimed.
    Blocked,
    /// The core can't be built on, upgraded or replaced.
    IsCore,
    UnknownBuilding,
    HasBuilding,
    NoBuilding,
    SameBuilding,
    WrongTerrain,
    MaxLevel,
    CannotAfford {
        missing: PerResource<Amount>,
    },
}

/// What an action costs. The refund can be used to pay the cost.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Price {
    pub cost: PerResource<Amount>,
    pub refund: PerResource<Amount>,
}

/// What the player can see of a tile.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TileView {
    pub terrain: String,
    pub owned: bool,
    pub building: Option<BuildingView>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuildingView {
    pub building: String,
    pub level: u16,
    /// Extra income from neighbours, in percent.
    pub boost: u32,
    /// `None` at the highest level.
    pub upgrade_cost: Option<PerResource<Amount>>,
}

/// New values for whatever may have changed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diff {
    pub tick: u64,
    pub stock: PerResource<Amount>,
    /// The same for every resource.
    pub cap: Amount,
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
        let mut game = Game {
            map: generate(spec, seed),
            meta: Meta {
                revealed: BTreeMap::new(),
            },
            run: Run {
                map: map_id.to_owned(),
                seed,
                tick: 0,
                owned: BTreeSet::new(),
                buildings: BTreeMap::new(),
                stock: data.economy.starting_stock.clone(),
                total_produced: PerResource::default(),
            },
            data,
        };
        game.take(Hex::CENTRE);
        Ok(game)
    }

    pub fn map_id(&self) -> &str {
        &self.run.map
    }

    pub fn seed(&self) -> u32 {
        self.run.seed
    }

    pub fn stock(&self) -> &PerResource<Amount> {
        &self.run.stock
    }

    pub fn total_produced(&self) -> &PerResource<Amount> {
        &self.run.total_produced
    }

    /// Every tile the player can see.
    pub fn tiles(&self) -> BTreeMap<Hex, TileView> {
        let revealed = self.meta.revealed.get(&self.run.map);
        self.tile_views(revealed.into_iter().flatten().copied())
    }

    /// Cost of the next claim, or `None` when only blocked tiles are left.
    pub fn claim_cost(&self) -> Option<PerResource<Amount>> {
        let mut unowned = self.map.keys().filter(|t| !self.run.owned.contains(t));
        if unowned.all(|&tile| self.is_blocked(tile)) {
            return None;
        }
        // The core wasn't claimed.
        self.data.tables.claim.entry(self.run.owned.len() - 1)
    }

    /// Cost of a new building. `building` must exist in the data.
    fn build_cost(&self, building: &str) -> PerResource<Amount> {
        let placed = self.run.buildings.values();
        let count = placed.filter(|p| p.building == building).count();
        self.data.tables.buildings[building]
            .build
            .entry(count)
            .expect("the table is as long as the largest map")
    }

    /// The whole view: what a diff would be if everything had changed.
    pub fn view(&self) -> Diff {
        let revealed = self.meta.revealed.get(&self.run.map);
        self.diff(revealed.into_iter().flatten().copied())
    }

    /// Whether an action is possible now, and if so, what it costs.
    pub fn check(&self, action: &Action) -> Result<Price, Reason> {
        let price = match action {
            Action::Claim { tile } => self.claim_price(*tile),
            Action::Build { tile, building } => self.build_price(*tile, building),
            Action::Upgrade { tile } => self.upgrade_price(*tile),
            Action::Replace { tile, building } => self.replace_price(*tile, building),
        }?;
        let funds = self.run.stock.plus(&price.refund);
        match funds.missing(&price.cost) {
            Some(missing) => Err(Reason::CannotAfford { missing }),
            None => Ok(price),
        }
    }

    /// Does the action, or changes nothing and says why.
    pub fn dispatch(&mut self, action: Action) -> Result<Diff, Reason> {
        let price = self.check(&action)?;
        self.run.stock = self.run.stock.plus(&price.refund).minus(&price.cost);
        let changed = match action {
            Action::Claim { tile } => self.take(tile),
            Action::Build { tile, building } | Action::Replace { tile, building } => {
                let placed = Placed {
                    building,
                    level: 1,
                    spent: price.cost,
                };
                self.run.buildings.insert(tile, placed);
                self.with_neighbours(tile)
            }
            Action::Upgrade { tile } => {
                if let Some(placed) = self.run.buildings.get_mut(&tile) {
                    placed.level += 1;
                    placed.spent = placed.spent.plus(&price.cost);
                }
                self.with_neighbours(tile)
            }
        };
        Ok(self.diff(changed))
    }

    /// Lets time pass, one tick at a time. A tick's income depends on the
    /// stock at its start.
    pub fn advance(&mut self, ticks: u32) -> Diff {
        // Only actions change these.
        let income = self.full_income();
        let cap = self.cap();
        for _ in 0..ticks {
            let stock = &self.run.stock;
            let received = income.zip(stock, |income, stock| soft_cap(income, stock, cap));
            self.run.stock = stock.plus(&received);
            self.run.total_produced = self.run.total_produced.plus(&received);
        }
        self.run.tick += u64::from(ticks);
        self.diff([])
    }

    fn claim_price(&self, tile: Hex) -> Result<Price, Reason> {
        if !self.is_revealed(tile) {
            return Err(Reason::Hidden);
        }
        if self.run.owned.contains(&tile) {
            return Err(Reason::AlreadyOwned);
        }
        if self.is_blocked(tile) {
            return Err(Reason::Blocked);
        }
        if !tile.neighbours().iter().any(|n| self.run.owned.contains(n)) {
            return Err(Reason::NotAdjacent);
        }
        let cost = self
            .claim_cost()
            .expect("an unowned tile exists, and the data has a cost for every tile");
        Ok(Price {
            cost,
            ..Price::default()
        })
    }

    fn build_price(&self, tile: Hex, building: &str) -> Result<Price, Reason> {
        if self.placed(tile)?.is_some() {
            return Err(Reason::HasBuilding);
        }
        self.check_fits(tile, building)?;
        Ok(Price {
            cost: self.build_cost(building),
            ..Price::default()
        })
    }

    fn upgrade_price(&self, tile: Hex) -> Result<Price, Reason> {
        let placed = self.placed(tile)?.ok_or(Reason::NoBuilding)?;
        Ok(Price {
            cost: self.upgrade_cost(placed).ok_or(Reason::MaxLevel)?,
            ..Price::default()
        })
    }

    fn replace_price(&self, tile: Hex, building: &str) -> Result<Price, Reason> {
        let placed = self.placed(tile)?.ok_or(Reason::NoBuilding)?;
        self.check_fits(tile, building)?;
        if placed.building == building {
            return Err(Reason::SameBuilding);
        }
        let half = |amount: Amount| {
            Amount::from_micros(amount.micros() / 2).expect("half of a valid amount is valid")
        };
        Ok(Price {
            cost: self.build_cost(building),
            refund: placed.spent.map(half),
        })
    }

    /// The building on an owned tile, if any.
    fn placed(&self, tile: Hex) -> Result<Option<&Placed>, Reason> {
        if !self.run.owned.contains(&tile) {
            return Err(Reason::NotOwned);
        }
        if tile == Hex::CENTRE {
            return Err(Reason::IsCore);
        }
        Ok(self.run.buildings.get(&tile))
    }

    fn check_fits(&self, tile: Hex, building: &str) -> Result<(), Reason> {
        let building = self.data.buildings.get(building);
        let terrain = &building.ok_or(Reason::UnknownBuilding)?.terrain;
        if terrain.contains(&self.map[&tile]) {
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

    /// How much of each resource fits before the soft cap sets in.
    fn cap(&self) -> Amount {
        let mut cap = self.data.economy.base_cap;
        for placed in self.run.buildings.values() {
            let table = &self.data.tables.buildings[&placed.building].capacity;
            let levels = table.iter().flatten().take(placed.level.into());
            for amount in levels.filter_map(|&micros| Amount::from_micros(micros)) {
                cap = cap.saturating_add(amount);
            }
        }
        cap
    }

    /// Income per tick before the soft cap.
    fn full_income(&self) -> PerResource<Amount> {
        let core = &self.data.economy.core_income_per_second;
        let mut income = core.map(|rate| per_tick(rate, 1, 0));
        for (&tile, placed) in &self.run.buildings {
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
        let placed = neighbours.iter().filter_map(|n| self.run.buildings.get(n));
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
        near.filter(|n| self.run.owned.contains(n))
            .chain([tile])
            .collect()
    }

    fn is_blocked(&self, tile: Hex) -> bool {
        self.data.terrain[&self.map[&tile]].blocked
    }

    fn is_revealed(&self, tile: Hex) -> bool {
        self.meta
            .revealed
            .get(&self.run.map)
            .is_some_and(|tiles| tiles.contains(&tile))
    }

    /// Owns a tile and reveals its neighbours. Returns every tile that changed.
    fn take(&mut self, tile: Hex) -> Vec<Hex> {
        self.run.owned.insert(tile);
        let revealed = self.meta.revealed.entry(self.run.map.clone()).or_default();
        revealed.insert(tile);
        let mut changed = vec![tile];
        for next in tile.neighbours() {
            if self.map.contains_key(&next) && revealed.insert(next) {
                changed.push(next);
            }
        }
        changed
    }

    fn diff(&self, changed: impl IntoIterator<Item = Hex>) -> Diff {
        let cap = self.cap();
        let per_second = |full, stock| per_second(soft_cap(full, stock, cap));
        let buildings = self.data.buildings.keys();
        Diff {
            tick: self.run.tick,
            stock: self.run.stock.clone(),
            cap,
            income_per_second: self.full_income().zip(&self.run.stock, per_second),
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
                let placed = self.run.buildings.get(&tile);
                let view = TileView {
                    terrain: self.map[&tile].clone(),
                    owned: self.run.owned.contains(&tile),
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DataFiles;

    const EAST: Hex = Hex { q: 1, r: 0 };
    const FAR_EAST: Hex = Hex { q: 2, r: 0 };

    fn units(timber: i64, stone: i64) -> PerResource<Amount> {
        let amount = |units| Amount::from_micros(units * Amount::UNIT).unwrap();
        PerResource {
            timber: amount(timber),
            stone: amount(stone),
            metal: Amount::ZERO,
        }
    }

    /// The 20-tile test map, made of plains only.
    fn game(stock: PerResource<Amount>) -> Game {
        let mut data = GameData::parse(DataFiles {
            economy: include_str!("../../../data/economy.toml"),
            terrain: include_str!("../../../data/terrain.toml"),
            buildings: include_str!("../../../data/buildings.toml"),
            maps: include_str!("../../../data/maps.toml"),
            costs: include_str!("../../../data/costs.toml"),
            tables: include_str!("../../../data/tables.toml"),
        })
        .unwrap();
        data.maps.get_mut("test").unwrap().mix = BTreeMap::from([("plains".to_owned(), 1)]);
        let mut game = Game::new(data, "test", 1).unwrap();
        game.run.stock = stock;
        game
    }

    #[track_caller]
    fn assert_rejected(game: &mut Game, tile: Hex, reason: Reason) {
        let before = (game.meta.clone(), game.run.clone());
        assert_eq!(game.dispatch(Action::Claim { tile }), Err(reason));
        assert_eq!((game.meta.clone(), game.run.clone()), before);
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
        assert!(game.map.contains_key(&FAR_EAST));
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
        game.meta.revealed.get_mut("test").unwrap().insert(FAR_EAST);
        assert_rejected(&mut game, FAR_EAST, Reason::NotAdjacent);
    }

    #[test]
    fn rejects_blocked_terrain() {
        let mut game = game(units(1000, 1000));
        game.map.insert(EAST, "water".to_owned());
        assert_rejected(&mut game, EAST, Reason::Blocked);
    }

    #[test]
    fn no_claim_cost_when_only_water_is_left() {
        let mut game = game(units(0, 0));
        assert!(game.claim_cost().is_some());
        for (tile, terrain) in &mut game.map {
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
        assert_eq!(game.run.owned.len(), 20);
        assert_eq!(game.claim_cost(), None);
    }

    const WEST: Hex = Hex { q: -1, r: 0 };
    const SOUTH_EAST: Hex = Hex { q: 0, r: 1 };

    fn build(tile: Hex, building: &str) -> Action {
        let building = building.to_owned();
        Action::Build { tile, building }
    }

    fn replace(tile: Hex, building: &str) -> Action {
        let building = building.to_owned();
        Action::Replace { tile, building }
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
        let tiles: Vec<Hex> = game.map.keys().copied().collect();
        for tile in tiles {
            game.take(tile);
        }
        game.map.insert(EAST, "forest".to_owned());
        game.map.insert(SOUTH_EAST, "hills".to_owned());
        rich(&mut game);
        game
    }

    fn rich(game: &mut Game) {
        game.run.stock = micros(1_000_000_000_000, 1_000_000_000_000, 1_000_000_000_000);
    }

    #[track_caller]
    fn assert_refused(game: &mut Game, action: Action, reason: Reason) {
        let before = (game.meta.clone(), game.run.clone());
        assert_eq!(game.dispatch(action), Err(reason));
        assert_eq!((game.meta.clone(), game.run.clone()), before);
    }

    #[test]
    fn building_pays_and_produces() {
        let mut game = settled();
        game.run.stock = units(15, 5);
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
        game.run.stock = micros(21_750_000, 7_250_000, 0);
        let diff = game.dispatch(Action::Upgrade { tile: EAST }).unwrap();
        assert_eq!(diff.stock, units(0, 0));
        assert_eq!(diff.income_per_second.timber.micros(), 3_000_000);
    }

    #[test]
    fn warehouses_raise_the_cap_and_later_cost_metal() {
        let mut game = settled();
        assert_eq!(game.view().cap, units(100, 0).timber);
        let diff = game.dispatch(build(WEST, "warehouse")).unwrap();
        assert_eq!(diff.cap, units(180, 0).timber);
        let diff = game.dispatch(Action::Upgrade { tile: WEST }).unwrap();
        assert_eq!(diff.cap, units(296, 0).timber);
        let next = diff.tiles[&WEST].building.clone().unwrap().upgrade_cost;
        assert_eq!(next, Some(micros(37_845_000, 25_230_000, 10_000_000)));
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
        game.run.stock = units(0, 0);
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
    fn replacing_refunds_half_of_everything_spent() {
        let mut game = settled();
        game.map.insert(EAST, "forested_hills".to_owned());
        game.dispatch(build(EAST, "lumberjack")).unwrap();
        game.dispatch(Action::Upgrade { tile: EAST }).unwrap();
        // Spent 36.75 timber and 12.25 stone. A quarry costs 10 and 12.
        game.run.stock = units(0, 0);
        let missing = micros(0, 5_875_000, 0);
        assert_refused(
            &mut game,
            replace(EAST, "quarry"),
            Reason::CannotAfford { missing },
        );
        game.run.stock = micros(0, 5_875_000, 0);
        let diff = game.dispatch(replace(EAST, "quarry")).unwrap();
        assert_eq!(diff.stock, micros(8_375_000, 0, 0));
        let view = diff.tiles[&EAST].building.as_ref().unwrap();
        assert_eq!((view.building.as_str(), view.level), ("quarry", 1));
        assert_eq!(diff.build_costs["lumberjack"], units(15, 5));
    }

    #[test]
    fn says_why_building_is_not_possible() {
        let mut game = settled();
        game.run.owned.remove(&FAR_EAST);
        assert_refused(&mut game, build(FAR_EAST, "warehouse"), Reason::NotOwned);
        assert_refused(&mut game, build(Hex::CENTRE, "warehouse"), Reason::IsCore);
        assert_refused(&mut game, build(EAST, "casino"), Reason::UnknownBuilding);
        assert_refused(&mut game, build(EAST, "warehouse"), Reason::WrongTerrain);
        assert_refused(
            &mut game,
            Action::Upgrade { tile: EAST },
            Reason::NoBuilding,
        );
        assert_refused(&mut game, replace(EAST, "lumberjack"), Reason::NoBuilding);

        game.dispatch(build(EAST, "lumberjack")).unwrap();
        assert_refused(&mut game, build(EAST, "lumber_mill"), Reason::HasBuilding);
        assert_refused(&mut game, replace(EAST, "lumberjack"), Reason::SameBuilding);
        assert_refused(&mut game, replace(EAST, "warehouse"), Reason::WrongTerrain);

        game.run.stock = units(0, 0);
        let missing = micros(21_750_000, 7_250_000, 0);
        let reason = Reason::CannotAfford { missing };
        assert_refused(&mut game, Action::Upgrade { tile: EAST }, reason);
        game.run.buildings.get_mut(&EAST).unwrap().level = 40;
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
            replace(mill, "warehouse"),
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
        game.run.stock.timber = Amount::parse("99.9").unwrap();
        assert_eq!(game.advance(1).stock.timber.micros(), 100_000_000);
        assert_eq!(game.advance(1).stock.timber.micros(), 100_100_000);
        assert_eq!(game.advance(1).stock.timber.micros(), 100_199_900);
    }

    #[test]
    fn splitting_time_changes_nothing() {
        let mut start = settled();
        start.dispatch(build(EAST, "lumberjack")).unwrap();
        start.run.stock = units(0, 0);
        let mut whole = start.clone();
        whole.advance(5000);
        for split in [0, 1, 499, 500, 501, 4999] {
            let mut parts = start.clone();
            parts.advance(split);
            parts.advance(5000 - split);
            assert_eq!(parts.run, whole.run);
        }
        // Long enough to have passed the cap.
        assert!(whole.run.stock.timber > whole.cap());
    }

    /// Every tile is full of the wrong thing and too upgraded to go on.
    #[test]
    fn replacing_leads_out_of_a_dead_end() {
        let mut game = settled();
        let tiles: Vec<Hex> = game.run.owned.iter().copied().collect();
        for tile in tiles {
            if tile != Hex::CENTRE {
                let placed = Placed {
                    building: "smelter".to_owned(),
                    level: 20,
                    spent: PerResource::default(),
                };
                game.run.buildings.insert(tile, placed);
            }
        }
        game.run.stock = units(0, 0);
        game.advance(20_000);
        assert!(game.check(&Action::Upgrade { tile: WEST }).is_err());
        assert!(game.dispatch(replace(WEST, "warehouse")).is_ok());
    }

    /// The largest map the data allows, filled with one building type.
    #[test]
    fn a_full_map_still_has_a_next_price() {
        let mut data = game(units(0, 0)).data;
        let largest = data.tables.claim.timber.len();
        data.maps.get_mut("test").unwrap().tiles = u16::try_from(largest).unwrap();
        let mut game = Game::new(data, "test", 1).unwrap();
        let tiles: Vec<Hex> = game.map.keys().copied().collect();
        for tile in tiles {
            game.take(tile);
            if tile != Hex::CENTRE {
                game.run.stock = PerResource::default().map(|_| Amount::MAX);
                game.dispatch(build(tile, "warehouse")).unwrap();
            }
        }
        assert_eq!(game.run.buildings.len(), largest - 1);
        assert!(game.view().build_costs["warehouse"].timber > Amount::ZERO);
    }
}
