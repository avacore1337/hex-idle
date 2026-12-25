//! Native tools around the simulation.

pub mod bots;
pub mod islands;
pub mod news;
mod parquet;
pub mod report;
pub mod search;
pub mod value;

use std::fs;
use std::path::Path;

use hex_core::{Action, DataError, DataFiles, Game, GameData, Hex, Reason, Tutorial, UnknownMap};

/// Loads game data from a folder at runtime.
pub fn load_data(dir: &Path) -> Result<GameData, DataError> {
    let read = |file: &str| {
        let path = dir.join(file);
        fs::read_to_string(&path)
            .map_err(|e| DataError::new(file, "", format!("can't read {}: {e}", path.display())))
    };
    let data = GameData::parse(DataFiles {
        economy: &read(DataFiles::ECONOMY)?,
        terrain: &read(DataFiles::TERRAIN)?,
        maps: &read(DataFiles::MAPS)?,
        buildings: &read(DataFiles::BUILDINGS)?,
        upgrades: &read(DataFiles::UPGRADES)?,
        costs: &read(DataFiles::COSTS)?,
        tables: &read(DataFiles::TABLES)?,
    })?;
    // The frozen data for tests has none.
    if dir.join(Tutorial::FILE).exists() {
        data.with_tutorial(&read(Tutorial::FILE)?)
    } else {
        Ok(data)
    }
}

/// Plays by choosing at random among everything that is possible, `actions`
/// times. `choices` seeds those choices; `seed` is the map's.
pub fn play_randomly(
    data: &GameData,
    map: &str,
    seed: u32,
    choices: u64,
    actions: u32,
) -> Result<Game, UnknownMap> {
    play_runs(data, map, seed, choices, actions, 1)
}

/// Like [`play_randomly`], but sets sail after `actions` actions, buys random
/// upgrades and starts again, until the last of `runs` runs.
pub fn play_runs(
    data: &GameData,
    map: &str,
    seed: u32,
    choices: u64,
    actions: u32,
    runs: u32,
) -> Result<Game, UnknownMap> {
    let mut game = Game::new(data.clone(), map, seed)?;
    let mut random = Random(choices);
    for run in 1..=runs {
        play_run(data, &mut game, &mut random, actions);
        if run < runs {
            // The first run can't end before the core is high enough.
            while game.check(&Action::SetSail).is_err() {
                play_run(data, &mut game, &mut random, 10);
            }
            sail(data, &mut game, &mut random, map);
        }
    }
    Ok(game)
}

fn sail(data: &GameData, game: &mut Game, random: &mut Random, map: &str) {
    let possible = "nothing else happens between runs";
    game.dispatch(Action::SetSail).expect(possible);
    loop {
        let all = data.upgrades.keys().map(|upgrade| Action::BuyUpgrade {
            upgrade: upgrade.clone(),
        });
        let mut buys: Vec<Action> = all.filter(|buy| game.check(buy).is_ok()).collect();
        let Some(count) = u32::try_from(buys.len()).ok().filter(|&n| n > 0) else {
            break;
        };
        let buy = buys.swap_remove(random.below(count) as usize);
        game.dispatch(buy).expect("it was just checked");
    }
    let map = map.to_owned();
    game.dispatch(Action::StartRun { map }).expect(possible);
}

fn play_run(data: &GameData, game: &mut Game, random: &mut Random, actions: u32) {
    let mut done = 0;
    while done < actions {
        game.advance(1 + random.below(3000));
        let mut possible = possible_actions(game, data, false);
        // Destroying is always possible, so keep it rare.
        if random.below(20) > 0 {
            possible.retain(|a| !matches!(a, Action::Destroy { .. } | Action::Surrender { .. }));
        }
        if let Some(count) = u32::try_from(possible.len()).ok().filter(|&n| n > 0) {
            let action = possible.swap_remove(random.below(count) as usize);
            game.dispatch(action).expect("it was just checked");
            done += 1;
        }
    }
    game.advance(random.below(3000));
}

/// Every action on a tile that would succeed now. With `too_dear`, also those that
/// only lack resources.
pub fn possible_actions(game: &Game, data: &GameData, too_dear: bool) -> Vec<Action> {
    let on_tile = |tile: Hex| {
        let builds = data.buildings.keys().map(move |building| Action::Build {
            tile,
            building: building.clone(),
        });
        [
            Action::Claim { tile },
            Action::Upgrade { tile },
            Action::Destroy { tile },
            Action::Surrender { tile },
            Action::ClaimRuins { tile },
        ]
        .into_iter()
        .chain(builds)
    };
    game.tiles()
        .into_keys()
        .flat_map(on_tile)
        .filter(|action| match game.check(action) {
            Ok(_) => true,
            Err(reason) => too_dear && matches!(reason, Reason::CannotAfford { .. }),
        })
        .collect()
}

/// `SplitMix64`.
#[derive(Clone)]
struct Random(u64);

impl Random {
    fn below(&mut self, limit: u32) -> u32 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        (z % u64::from(limit)) as u32
    }
}
