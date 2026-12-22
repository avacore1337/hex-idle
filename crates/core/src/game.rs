//! Game state and the actions that change it.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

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
    /// Includes the core.
    owned: BTreeSet<Hex>,
    stock: PerResource<Amount>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Claim { tile: Hex },
}

/// Why an action isn't possible.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reason {
    /// Also given for positions outside the map, so it doesn't leak the edge.
    Hidden,
    AlreadyOwned,
    NotAdjacent,
    /// The terrain can't be claimed.
    Blocked,
    CannotAfford {
        missing: PerResource<Amount>,
    },
}

/// What the player can see of a tile.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TileView {
    pub terrain: String,
    pub owned: bool,
}

/// New values for whatever an action may have changed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diff {
    pub stock: PerResource<Amount>,
    /// `None` when there is nothing left to claim.
    pub claim_cost: Option<PerResource<Amount>>,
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
                owned: BTreeSet::new(),
                stock: data.economy.starting_stock.clone(),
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

    /// Every tile the player can see.
    pub fn tiles(&self) -> BTreeMap<Hex, TileView> {
        let revealed = self.meta.revealed.get(&self.run.map);
        self.view(revealed.into_iter().flatten().copied())
    }

    /// Cost of the next claim, or `None` when only blocked tiles are left.
    pub fn claim_cost(&self) -> Option<PerResource<Amount>> {
        let mut unowned = self.map.keys().filter(|t| !self.run.owned.contains(t));
        if unowned.all(|&tile| self.is_blocked(tile)) {
            return None;
        }
        // The core wasn't claimed.
        self.data.tables.claim_cost(self.run.owned.len() - 1)
    }

    /// Whether `tile` can be claimed now, and if so, what it costs.
    pub fn check_claim(&self, tile: Hex) -> Result<PerResource<Amount>, Reason> {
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
        match self.run.stock.missing(&cost) {
            Some(missing) => Err(Reason::CannotAfford { missing }),
            None => Ok(cost),
        }
    }

    /// Does the action, or changes nothing and says why.
    pub fn dispatch(&mut self, action: Action) -> Result<Diff, Reason> {
        match action {
            Action::Claim { tile } => {
                let cost = self.check_claim(tile)?;
                self.run.stock = self.run.stock.minus(&cost);
                let changed = self.take(tile);
                Ok(Diff {
                    stock: self.run.stock.clone(),
                    claim_cost: self.claim_cost(),
                    tiles: self.view(changed),
                })
            }
        }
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

    fn view(&self, tiles: impl IntoIterator<Item = Hex>) -> BTreeMap<Hex, TileView> {
        tiles
            .into_iter()
            .map(|tile| {
                let view = TileView {
                    terrain: self.map[&tile].clone(),
                    owned: self.run.owned.contains(&tile),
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
                .find(|&t| game.check_claim(t).is_ok())
                .expect("a tile can be claimed");
            game.dispatch(Action::Claim { tile }).unwrap();
        }
        assert_eq!(game.run.owned.len(), 20);
        assert_eq!(game.claim_cost(), None);
    }
}
