//! Cheats and presets for testing. Only built with the `dev` feature.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::data::from_toml;
use crate::{Action, Amount, DataError, Diff, Game, GameData, Hex, PerResource, Reason};

/// Changes the game in ways the rules don't allow. Used as an action, so that
/// replays include it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Cheat {
    /// Does an action without paying.
    Free {
        action: Box<Action>,
    },
    /// Ends the run whether or not a ship can come.
    SetSail,
    SetStock {
        stock: PerResource<Amount>,
    },
    /// Sets every resource to this many times the cap.
    Fill {
        caps: Amount,
    },
    RevealAll,
    /// Only for scouts, time passes until one brings something home.
    HurryScouts,
    SetRelics {
        relics: u32,
    },
    /// What was brought home, not what is in store.
    SetGold {
        gold: Amount,
    },
    SetFaith {
        faith: Amount,
    },
    /// How many runs came before, which decides the next island. This run stays
    /// where it is.
    SetSailed {
        runs: u32,
    },
    SetCoreLevel {
        level: u16,
    },
    /// Also during a run. Level 0 takes it away.
    SetUpgrade {
        upgrade: String,
        level: u16,
    },
    /// To this step, or past it if its goal is already reached.
    JumpInTutorial {
        step: String,
    },
    /// Any tile on the map, even water.
    Own {
        tile: Hex,
    },
    /// Also owns the tile, and ignores its terrain.
    Place {
        tile: Hex,
        building: String,
        level: u16,
    },
}

/// A situation to start testing from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Preset {
    pub description: String,
    /// Its place in the progress of a game, counted from 1. Without one it is
    /// only for testing something.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stage: Option<u16>,
    pub map: String,
    /// Whether the tutorial is on.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub tutorial: bool,
    /// Starts at the shrine, after setting sail.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub at_shrine: bool,
    /// How many runs came before.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub sailed: u32,
    /// The one that a run after so many others has if left out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seed: Option<u32>,
    /// All land without anything of its own gets a building of this level.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub all_land: Option<u16>,
    /// Sets the stock to this many times the cap, instead of `stock`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fill: Option<Amount>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub empty_tiles: Vec<Hex>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub claimed_ruins: Vec<Hex>,
    /// The starting stock if left out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stock: Option<PerResource<Amount>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relics: Option<u32>,
    /// What was brought home.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gold: Option<Amount>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub faith: Option<Amount>,
    /// 1 if left out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub core_level: Option<u16>,
    /// Level by upgrade id.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub upgrades: BTreeMap<String, u16>,
    /// Level by tile, by building id.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub buildings: BTreeMap<String, BTreeMap<Hex, u16>>,
}

/// More about the state than the player gets to see.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Inspection {
    pub map: String,
    pub seed: u32,
    pub cheated: bool,
    pub state_hash: String,
    pub total_produced: PerResource<Amount>,
    /// Before the soft cap.
    pub full_income_per_second: PerResource<Amount>,
}

impl Preset {
    pub const FILE: &'static str = "dev/presets.toml";

    pub fn parse_all(text: &str) -> Result<BTreeMap<String, Preset>, DataError> {
        from_toml(Preset::FILE, text)
    }

    pub fn start(&self, data: GameData) -> Result<Game, String> {
        let spec = data.maps.get(&self.map);
        let own = spec.map(|spec| spec.seed_after(self.sailed));
        let seed = self.seed.or(own).unwrap_or(0);
        let mut game = Game::new(data, &self.map, seed).map_err(|e| e.to_string())?;

        let mut cheats: Vec<Cheat> = Vec::new();
        let sailed = Some(self.sailed).filter(|&runs| runs > 0);
        cheats.extend(sailed.map(|runs| Cheat::SetSailed { runs }));
        cheats.extend(self.upgrades.iter().map(|(upgrade, &level)| {
            let upgrade = upgrade.clone();
            Cheat::SetUpgrade { upgrade, level }
        }));
        cheats.extend(self.faith.map(|faith| Cheat::SetFaith { faith }));
        cheats.extend(self.core_level.map(|level| Cheat::SetCoreLevel { level }));
        cheats.extend(self.empty_tiles.iter().map(|&tile| Cheat::Own { tile }));
        for &tile in &self.claimed_ruins {
            cheats.push(Cheat::Own { tile });
            let action = Box::new(Action::ClaimRuins { tile });
            cheats.push(Cheat::Free { action });
        }
        for (building, tiles) in &self.buildings {
            cheats.extend(tiles.iter().map(|(&tile, &level)| Cheat::Place {
                tile,
                building: building.clone(),
                level,
            }));
        }
        if let Some(level) = self.all_land {
            let used: Vec<Hex> = self
                .buildings
                .values()
                .flat_map(BTreeMap::keys)
                .copied()
                .collect();
            cheats.extend(game.on_all_land(level, &used));
        }
        match (&self.stock, self.fill) {
            (Some(_), Some(_)) => return Err("needs either `stock` or `fill`, not both".into()),
            (Some(stock), None) => cheats.push(Cheat::SetStock {
                stock: stock.clone(),
            }),
            (None, Some(caps)) => cheats.push(Cheat::Fill { caps }),
            (None, None) => {}
        }
        // Setting sail adds to both.
        cheats.extend(self.at_shrine.then_some(Cheat::SetSail));
        cheats.extend(self.relics.map(|relics| Cheat::SetRelics { relics }));
        cheats.extend(self.gold.map(|gold| Cheat::SetGold { gold }));
        let actions = cheats.into_iter().map(|cheat| Action::Cheat { cheat });
        let tutorial = Action::SetTutorial { on: self.tutorial };
        for action in actions.chain([tutorial]) {
            game.dispatch(action.clone())
                .map_err(|reason| format!("{action:?} isn't possible: {reason:?}"))?;
        }
        Ok(game)
    }
}

#[allow(clippy::trivially_copy_pass_by_ref)] // serde wants it like this.
fn is_zero(number: &u32) -> bool {
    *number == 0
}

impl Game {
    /// Puts a building on all land except for these tiles, and takes what is in
    /// ruins. Neighbours get different ones, as far as the terrain allows.
    fn on_all_land(&self, level: u16, except: &[Hex]) -> Vec<Cheat> {
        let mut cheats = Vec::new();
        for (&tile, terrain) in &self.state().run.map {
            if tile == Hex::CENTRE || self.is_blocked(tile) || except.contains(&tile) {
                continue;
            }
            let mut terrain = terrain;
            if let Some(ruins) = &self.data().terrain[terrain].ruins {
                cheats.push(Cheat::Own { tile });
                let action = Box::new(Action::ClaimRuins { tile });
                cheats.push(Cheat::Free { action });
                terrain = &ruins.becomes;
            }
            let buildings = self.data().buildings.iter();
            let fits: Vec<&String> = buildings
                .filter(|(_, b)| {
                    b.terrain.contains(terrain) && b.has_levels() && b.town_hall.is_none()
                })
                .map(|(id, _)| id)
                .collect();
            let turn = usize::try_from((tile.q + 2 * tile.r).rem_euclid(60)).unwrap_or(0);
            cheats.push(match fits.get(turn % fits.len().max(1)) {
                Some(building) => Cheat::Place {
                    tile,
                    building: (*building).clone(),
                    level,
                },
                None => Cheat::Own { tile },
            });
        }
        cheats
    }

    /// The current situation in the format of `presets.toml`.
    pub fn to_preset(&self, name: &str) -> String {
        let run = &self.state().run;
        let mut buildings: BTreeMap<String, BTreeMap<Hex, u16>> = BTreeMap::new();
        for (&tile, placed) in &run.buildings {
            let tiles = buildings.entry(placed.building.clone()).or_default();
            tiles.insert(tile, placed.level);
        }
        let empty = |tile: &&Hex| **tile != Hex::CENTRE && !run.buildings.contains_key(tile);
        let preset = Preset {
            description: "Exported from the dev UI.".to_owned(),
            stage: None,
            map: run.map_id.clone(),
            tutorial: !self.state().meta.tutorial.off,
            at_shrine: run.ended,
            // Setting sail counts once more.
            sailed: self.state().meta.sailed - u32::from(run.ended),
            seed: Some(run.seed),
            all_land: None,
            fill: None,
            empty_tiles: run.owned.iter().filter(empty).copied().collect(),
            claimed_ruins: run.claimed_ruins.iter().copied().collect(),
            stock: Some(run.stock.clone()),
            relics: Some(self.state().meta.relics),
            gold: Some(self.state().meta.gold),
            faith: Some(run.faith),
            core_level: Some(run.core_level),
            upgrades: self.state().meta.upgrades.clone(),
            buildings,
        };
        toml::to_string(&BTreeMap::from([(name, preset)])).expect("a preset is valid TOML")
    }

    pub fn inspect(&self) -> Inspection {
        Inspection {
            map: self.map_id().to_owned(),
            seed: self.seed(),
            cheated: self.state().meta.cheated,
            state_hash: self.state_hash(),
            total_produced: self.total_produced().clone(),
            full_income_per_second: self.full_income_per_second(),
        }
    }

    /// Lets time pass until `action` is possible, for at most `max_ticks`. If
    /// that doesn't happen, no time passes at all.
    pub fn advance_until(&mut self, action: &Action, max_ticks: u32) -> Result<Diff, Reason> {
        let cost = self.price(action)?;
        let mut trial = self.clone();
        // Stock never falls while waiting. So look for the last moment that is
        // too early, in steps that double and then halve again.
        let (mut passed, mut step, mut growing) = (0, 1, true);
        while step > 0 {
            let Some(missing) = trial.stock().missing(&cost) else {
                break;
            };
            let mut next = trial.clone();
            if passed + u64::from(step) <= u64::from(max_ticks) {
                next.pass_time(step);
                // If one of the missing resources stands still, it always will,
                // unless a market starts to sell something later.
                let gained = next.stock().minus(trial.stock());
                let stuck = missing.zip(&gained, |missing, gained| {
                    if gained == Amount::ZERO {
                        missing
                    } else {
                        Amount::ZERO
                    }
                });
                if stuck != PerResource::default() && !self.has_market() {
                    break;
                }
                if next.stock().missing(&cost).is_some() {
                    trial = next;
                    passed += u64::from(step);
                } else {
                    growing = false;
                }
            } else {
                growing = false;
            }
            step = if growing {
                step.saturating_mul(2)
            } else {
                step / 2
            };
        }
        if trial.check(action).is_err() && passed < u64::from(max_ticks) {
            trial.pass_time(1);
        }
        trial.check(action).or_else(|_| self.check(action))?;
        *self = trial;
        Ok(self.view())
    }

    pub(crate) fn check_cheat(&self, cheat: &Cheat) -> Result<(), Reason> {
        let on_map = |tile: &Hex| {
            let found = self.state().run.map.contains_key(tile);
            if found { Ok(()) } else { Err(Reason::Hidden) }
        };
        match cheat {
            Cheat::Free { action } => self.price(action).map(drop),
            Cheat::SetStock { .. }
            | Cheat::Fill { .. }
            | Cheat::RevealAll
            | Cheat::SetRelics { .. }
            | Cheat::SetGold { .. }
            | Cheat::SetFaith { .. }
            | Cheat::SetSailed { .. } => Ok(()),
            Cheat::HurryScouts if self.scouts_view().is_none() => Err(Reason::NoScouts),
            Cheat::HurryScouts if self.state().run.ended => Err(Reason::RunEnded),
            Cheat::HurryScouts => Ok(()),
            Cheat::SetSail if self.state().run.ended => Err(Reason::RunEnded),
            Cheat::SetSail => Ok(()),
            Cheat::SetUpgrade { upgrade, level } => {
                let upgrade = self.data().upgrades.get(upgrade);
                let levels = upgrade.ok_or(Reason::UnknownUpgrade)?.costs.len();
                if usize::from(*level) <= levels {
                    Ok(())
                } else {
                    Err(Reason::MaxLevel)
                }
            }
            Cheat::SetCoreLevel { level } => {
                let levels = 1..=self.data().economy.core_levels.len();
                if levels.contains(&usize::from(*level)) {
                    Ok(())
                } else {
                    Err(Reason::MaxLevel)
                }
            }
            Cheat::Own { tile } => on_map(tile),
            Cheat::JumpInTutorial { step } => {
                let known = self.data().tutorial.steps.iter().any(|s| s.id == *step);
                if known {
                    Ok(())
                } else {
                    Err(Reason::UnknownHint)
                }
            }
            Cheat::Place {
                tile,
                building,
                level,
            } => {
                on_map(tile)?;
                if *tile == Hex::CENTRE {
                    return Err(Reason::IsCore);
                }
                let table = self.data().tables.buildings.get(building);
                let table = table.ok_or(Reason::UnknownBuilding)?;
                let has_levels = self.data().buildings[building].has_levels();
                let levels = if has_levels {
                    table.upgrade.timber.len()
                } else {
                    1
                };
                if (1..=levels).contains(&usize::from(*level)) {
                    Ok(())
                } else {
                    Err(Reason::MaxLevel)
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::tests::{played, test_data};

    const EAST: Hex = Hex { q: 1, r: 0 };

    fn cheat(game: &mut Game, cheat: Cheat) -> Result<Diff, Reason> {
        game.dispatch(Action::Cheat { cheat })
    }

    fn new_game() -> Game {
        Game::new(test_data(), "first", 1).unwrap()
    }

    fn caps(text: &str) -> Cheat {
        let caps = Amount::parse(text).unwrap();
        Cheat::Fill { caps }
    }

    #[test]
    fn free_actions_cost_nothing_but_keep_the_rules() {
        let mut game = new_game();
        let claim = |tile| Cheat::Free {
            action: Box::new(Action::Claim { tile }),
        };
        let stock = game.stock().clone();
        let diff = cheat(&mut game, claim(EAST)).unwrap();
        assert_eq!(diff.stock, stock);
        assert!(diff.tiles[&EAST].owned);
        assert_eq!(cheat(&mut game, claim(EAST)), Err(Reason::AlreadyOwned));
    }

    #[test]
    fn placing_and_filling() {
        let mut game = new_game();
        let place = |tile, building: &str, level| Cheat::Place {
            tile,
            building: building.to_owned(),
            level,
        };
        let far = Hex { q: 4, r: 0 };
        let diff = cheat(&mut game, place(far, "warehouse", 2)).unwrap();
        assert_eq!(diff.cap.metal.to_string(), "296");
        assert!(diff.tiles[&far].owned);
        assert_eq!(
            cheat(&mut game, caps("1.5"))
                .unwrap()
                .stock
                .metal
                .to_string(),
            "444"
        );

        let mut refused = |cheat_: Cheat| cheat(&mut game, cheat_).unwrap_err();
        assert_eq!(refused(place(far, "casino", 1)), Reason::UnknownBuilding);
        assert_eq!(refused(place(far, "quarry", 0)), Reason::MaxLevel);
        assert_eq!(refused(place(far, "quarry", 41)), Reason::MaxLevel);
        assert_eq!(refused(place(Hex::CENTRE, "quarry", 1)), Reason::IsCore);
        assert_eq!(
            refused(Cheat::Own {
                tile: Hex { q: 9, r: 9 }
            }),
            Reason::Hidden
        );
    }

    #[test]
    fn relics_and_upgrades() {
        let mut game = new_game();
        let set = |upgrade: &str, level| Cheat::SetUpgrade {
            upgrade: upgrade.to_owned(),
            level,
        };
        // Sees two steps instead of one, during the run.
        let diff = cheat(&mut game, set("longer_sight", 1)).unwrap();
        assert_eq!(diff.tiles.len(), 19);
        cheat(&mut game, set("longer_sight", 0)).unwrap();
        assert!(game.state().meta.upgrades.is_empty());
        assert_eq!(
            cheat(&mut game, set("luck", 1)),
            Err(Reason::UnknownUpgrade)
        );
        assert_eq!(cheat(&mut game, set("smelter", 2)), Err(Reason::MaxLevel));

        for level in [0, 2] {
            let refused = cheat(&mut game, Cheat::SetCoreLevel { level });
            assert_eq!(refused, Err(Reason::MaxLevel));
        }
        cheat(&mut game, Cheat::SetCoreLevel { level: 1 }).unwrap();
        let relics = Cheat::SetRelics { relics: 9 };
        assert_eq!(cheat(&mut game, relics).unwrap().relics.owned, 9);
        game.dispatch(Action::SetSail).unwrap();
        let upgrade = "smelter".to_owned();
        let action = Box::new(Action::BuyUpgrade { upgrade });
        let diff = cheat(&mut game, Cheat::Free { action }).unwrap();
        assert_eq!(diff.relics.owned, 9);
        assert_eq!(game.shrine().bonuses.unlocked.len(), 1);
    }

    #[test]
    fn a_run_ends_only_once() {
        let mut game = new_game();
        cheat(&mut game, Cheat::SetSail).unwrap();
        assert_eq!(cheat(&mut game, Cheat::SetSail), Err(Reason::RunEnded));
        assert_eq!(game.state().meta.sailed, 1);
    }

    /// The tables only have a price for as many tiles as there is land.
    #[test]
    fn owning_the_water_too_has_a_price() {
        let mut game = new_game();
        let tiles: Vec<Hex> = game.state().run.map.keys().copied().collect();
        let land = game.data().tables.claim.timber.len();
        let extra = (0..).map(|q| Hex { q: 50 + q, r: 0 });
        let tiles: Vec<Hex> = tiles.into_iter().chain(extra).take(land + 20).collect();
        for &tile in &tiles {
            let map = &mut game.state_mut().run.map;
            map.entry(tile).or_insert_with(|| "water".to_owned());
        }
        let last = Hex { q: 0, r: 4 };
        for tile in tiles {
            if tile != Hex::CENTRE && tile != last {
                let building = "warehouse".to_owned();
                let level = 1;
                cheat(
                    &mut game,
                    Cheat::Place {
                        tile,
                        building,
                        level,
                    },
                )
                .unwrap();
            }
        }
        assert!(game.view().claim_cost.is_some());
        assert!(game.check(&Action::Claim { tile: last }).is_err());
    }

    #[test]
    fn revealing_everything() {
        let mut game = new_game();
        let diff = cheat(&mut game, Cheat::RevealAll).unwrap();
        assert_eq!(diff.tiles.len(), 61);
        assert_eq!(game.tiles().len(), 61);
    }

    #[test]
    fn cheating_is_marked_saved_and_replayed() {
        let mut game = played();
        assert!(!game.inspect().cheated);
        assert!(!game.save().contains("cheated"));
        cheat(&mut game, caps("2")).unwrap();
        game.advance(50);
        assert!(game.inspect().cheated);
        let loaded = Game::load(test_data(), &game.save()).unwrap();
        assert!(loaded.inspect().cheated);
        let replay = loaded.replay();
        assert!(replay.matches(&replay.play(test_data()).unwrap()));
    }

    #[test]
    fn waits_exactly_until_it_is_possible() {
        let mut game = new_game();
        let claim = Action::Claim { tile: EAST };
        // 10 more timber at 1 per second.
        assert_eq!(game.advance_until(&claim, 1000).unwrap().tick, 100);
        assert_eq!(game.advance_until(&claim, 1000).unwrap().tick, 100);

        // No metal without a mine, so don't even try.
        cheat(&mut game, Cheat::Own { tile: EAST }).unwrap();
        let unlock = Cheat::SetUpgrade {
            upgrade: "lumber_mill".to_owned(),
            level: 1,
        };
        cheat(&mut game, unlock).unwrap();
        let mill = Action::Build {
            tile: EAST,
            building: "lumber_mill".to_owned(),
        };
        let before = game.clone().state_hash();
        assert!(game.advance_until(&mill, u32::MAX).is_err());
        assert_eq!(game.state_hash(), before);
    }

    #[test]
    fn exported_presets_start_the_same_situation() {
        let mut game = played();
        cheat(
            &mut game,
            Cheat::Own {
                tile: Hex { q: 0, r: 2 },
            },
        )
        .unwrap();
        let text = game.to_preset("my_test");
        let preset = &Preset::parse_all(&text).unwrap()["my_test"];
        let started = preset.start(test_data()).unwrap();
        assert_eq!(started.stock(), game.stock());
        assert_eq!(started.state().run.owned, game.state().run.owned);
        assert_eq!(started.state().run.buildings, game.state().run.buildings);
    }

    /// Uses the current data, so a preset that no longer fits fails here.
    #[test]
    fn every_preset_starts() {
        let data = GameData::parse(crate::DataFiles {
            economy: include_str!("../../../data/economy.toml"),
            terrain: include_str!("../../../data/terrain.toml"),
            buildings: include_str!("../../../data/buildings.toml"),
            maps: include_str!("../../../data/maps.toml"),
            upgrades: include_str!("../../../data/upgrades.toml"),
            costs: include_str!("../../../data/costs.toml"),
            tables: include_str!("../../../data/tables.toml"),
        })
        .unwrap();
        let presets = include_str!("../../../data/dev/presets.toml");
        for (name, preset) in Preset::parse_all(presets).unwrap() {
            if let Err(error) = preset.start(data.clone()) {
                panic!("{name}: {error}");
            }
        }
    }
}
