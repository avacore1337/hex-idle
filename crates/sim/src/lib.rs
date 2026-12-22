//! Native tools around the simulation.

use std::fs;
use std::path::Path;

use hex_core::{Action, DataError, DataFiles, Game, GameData, Hex, UnknownMap};

/// Loads game data from a folder at runtime.
pub fn load_data(dir: &Path) -> Result<GameData, DataError> {
    let read = |file: &str| {
        let path = dir.join(file);
        fs::read_to_string(&path)
            .map_err(|e| DataError::new(file, "", format!("can't read {}: {e}", path.display())))
    };
    GameData::parse(DataFiles {
        economy: &read(DataFiles::ECONOMY)?,
        terrain: &read(DataFiles::TERRAIN)?,
        maps: &read(DataFiles::MAPS)?,
        buildings: &read(DataFiles::BUILDINGS)?,
        costs: &read(DataFiles::COSTS)?,
        tables: &read(DataFiles::TABLES)?,
    })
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
    let mut game = Game::new(data.clone(), map, seed)?;
    let mut random = Random(choices);
    let mut done = 0;
    while done < actions {
        game.advance(1 + random.below(3000));
        let mut possible = possible_actions(&game, data);
        // Destroying is always possible, so keep it rare.
        if random.below(20) > 0 {
            possible.retain(|a| !matches!(a, Action::Destroy { .. }));
        }
        if let Some(count) = u32::try_from(possible.len()).ok().filter(|&n| n > 0) {
            let action = possible.swap_remove(random.below(count) as usize);
            game.dispatch(action).expect("it was just checked");
            done += 1;
        }
    }
    game.advance(random.below(3000));
    Ok(game)
}

/// Every action that would succeed now.
pub fn possible_actions(game: &Game, data: &GameData) -> Vec<Action> {
    let on_tile = |tile: Hex| {
        let builds = data.buildings.keys().map(move |building| Action::Build {
            tile,
            building: building.clone(),
        });
        [
            Action::Claim { tile },
            Action::Upgrade { tile },
            Action::Destroy { tile },
        ]
        .into_iter()
        .chain(builds)
    };
    game.tiles()
        .into_keys()
        .flat_map(on_tile)
        .filter(|action| game.check(action).is_ok())
        .collect()
}

/// `SplitMix64`.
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
