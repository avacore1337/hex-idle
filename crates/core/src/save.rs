//! Saves and replays. Both are JSON text, so they can be copied and pasted.

use std::fmt;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::game::State;
use crate::{Action, Game, GameData, Hex};

/// Raise this when the format changes, and keep loading the old ones.
const SAVE_VERSION: u32 = 1;
const REPLAY_VERSION: u32 = 1;

/// Why a save or replay can't be used, for showing to the player.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadError(pub String);

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for LoadError {}

#[derive(Deserialize)]
struct Header {
    version: u32,
}

#[derive(Serialize)]
struct Versioned<'a, T> {
    version: u32,
    #[serde(flatten)]
    content: &'a T,
}

/// Everything needed to play a run again from its start.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Replay {
    pub map: String,
    pub seed: u32,
    pub steps: Vec<Step>,
    /// When the replay ends.
    pub ticks: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Step {
    pub tick: u64,
    pub action: Action,
}

impl Game {
    pub fn save(&self) -> String {
        to_json(SAVE_VERSION, self.state())
    }

    pub fn load(data: GameData, text: &str) -> Result<Game, LoadError> {
        let state: State = from_json(SAVE_VERSION, text)?;
        check_state(&data, &state)?;
        Ok(Game::from_state(data, state))
    }

    /// Changes whenever anything in the state does. The same on every platform.
    pub fn state_hash(&self) -> u64 {
        // FNV-1a, written out so that no library update can change it.
        self.save()
            .bytes()
            .fold(0xCBF2_9CE4_8422_2325, |hash, byte| {
                (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01B3)
            })
    }

    /// The current run so far.
    pub fn replay(&self) -> Replay {
        let run = &self.state().run;
        Replay {
            map: run.map_id.clone(),
            seed: run.seed,
            steps: run.steps.clone(),
            ticks: run.tick,
        }
    }
}

impl Replay {
    pub fn to_json(&self) -> String {
        to_json(REPLAY_VERSION, self)
    }

    pub fn from_json(text: &str) -> Result<Replay, LoadError> {
        from_json(REPLAY_VERSION, text)
    }

    /// Plays every step. Fails if one isn't possible, which means the rules
    /// or the data have changed since the replay was made.
    pub fn play(&self, data: GameData) -> Result<Game, LoadError> {
        let mut game =
            Game::new(data, &self.map, self.seed).map_err(|e| LoadError(e.to_string()))?;
        for (index, step) in self.steps.iter().enumerate() {
            advance_to(&mut game, step.tick)?;
            game.dispatch(step.action.clone())
                .map_err(|reason| LoadError(format!("step {index} isn't possible: {reason:?}")))?;
        }
        advance_to(&mut game, self.ticks)?;
        Ok(game)
    }
}

fn advance_to(game: &mut Game, tick: u64) -> Result<(), LoadError> {
    while game.tick() != tick {
        let left = tick
            .checked_sub(game.tick())
            .ok_or_else(|| LoadError(format!("tick {tick} is out of order")))?;
        game.advance(u32::try_from(left).unwrap_or(u32::MAX));
    }
    Ok(())
}

fn to_json<T: Serialize>(version: u32, content: &T) -> String {
    serde_json::to_string(&Versioned { version, content })
        .expect("maps have text keys, so nothing here can fail")
}

fn from_json<T: DeserializeOwned>(newest: u32, text: &str) -> Result<T, LoadError> {
    let unreadable = |e| LoadError(format!("can't read this: {e}"));
    let header: Header = serde_json::from_str(text).map_err(unreadable)?;
    match header.version {
        1 => serde_json::from_str(text).map_err(unreadable),
        version if version > newest => Err(LoadError(format!(
            "made by a newer version of the game (format {version}, this one reads up to {newest})"
        ))),
        version => Err(LoadError(format!("unknown format {version}"))),
    }
}

/// A save can be edited or damaged, and the game relies on all of this.
fn check_state(data: &GameData, state: &State) -> Result<(), LoadError> {
    let run = &state.run;
    let check = |ok: bool, problem: &str| {
        if ok {
            Ok(())
        } else {
            Err(LoadError(format!("damaged save: {problem}")))
        }
    };
    check(data.maps.contains_key(&run.map_id), "unknown map")?;
    let known = |terrain| data.terrain.contains_key(terrain);
    check(run.map.values().all(known), "unknown terrain")?;
    let limit = data.tables.claim.timber.len();
    check(run.map.len() <= limit, "the map is too large")?;
    check(run.owned.contains(&Hex::CENTRE), "the core is missing")?;
    let on_map = |tile| run.map.contains_key(tile);
    check(run.owned.iter().all(on_map), "owned tile outside the map")?;
    let revealed = state.meta.revealed.get(&run.map_id);
    let revealed = revealed.ok_or_else(|| LoadError("damaged save: nothing revealed".into()))?;
    check(revealed.iter().all(on_map), "revealed tile outside the map")?;
    check(run.owned.is_subset(revealed), "owned tile isn't revealed")?;
    for (tile, placed) in &run.buildings {
        check(
            run.owned.contains(tile) && *tile != Hex::CENTRE,
            "building on the wrong tile",
        )?;
        let table = data.tables.buildings.get(&placed.building);
        let table = table.ok_or_else(|| {
            LoadError(format!(
                "damaged save: unknown building {}",
                placed.building
            ))
        })?;
        let levels = 1..=table.upgrade.timber.len();
        check(
            levels.contains(&usize::from(placed.level)),
            "impossible building level",
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::tests::{played, real_data};

    #[test]
    fn loading_gives_back_the_same_game() {
        let mut game = played();
        let mut loaded = Game::load(real_data(), &game.save()).unwrap();
        assert_eq!(loaded.state(), game.state());
        assert_eq!(loaded.view(), game.view());
        assert_eq!(loaded.state_hash(), game.state_hash());
        // And it goes on in the same way.
        assert_eq!(loaded.advance(1234), game.advance(1234));
        assert_eq!(loaded.state_hash(), game.state_hash());
    }

    #[test]
    fn replays_repeat_the_run() {
        let game = played();
        let replay = Replay::from_json(&game.replay().to_json()).unwrap();
        assert_eq!(replay, game.replay());
        assert_eq!(replay.steps.len(), 4);
        assert_eq!(replay.play(real_data()).unwrap().state(), game.state());
    }

    #[test]
    fn impossible_replays_are_errors() {
        let mut replay = played().replay();
        replay.steps[0].tick = 0;
        let error = replay.play(real_data()).unwrap_err();
        assert!(error.0.contains("step 0 isn't possible"), "{error}");

        let mut replay = played().replay();
        replay.ticks = 1;
        let error = replay.play(real_data()).unwrap_err();
        assert!(error.0.contains("out of order"), "{error}");
    }

    #[test]
    fn hash_changes_with_the_state() {
        let mut game = played();
        let before = game.state_hash();
        game.advance(1);
        assert_ne!(game.state_hash(), before);
    }

    #[test]
    fn refuses_what_it_cannot_read() {
        let load = |text: &str| Game::load(real_data(), text).unwrap_err().0;
        assert!(load("hello").contains("can't read this"));
        assert!(load("{}").contains("missing field `version`"));
        assert!(load(r#"{"version":1}"#).contains("missing field"));
        assert!(load(r#"{"version":99}"#).contains("newer version"));
        assert!(load(r#"{"version":0}"#).contains("unknown format"));
    }

    #[test]
    fn refuses_damaged_saves() {
        let save = played().save();
        for (from, to, problem) in [
            (r#""map_id":"first""#, r#""map_id":"moon""#, "unknown map"),
            (r#""0,0":"plains""#, r#""0,0":"lava""#, "unknown terrain"),
            (r#""0,0":"plains","#, "", "outside the map"),
            (r#""owned":["0,0","#, r#""owned":["#, "core is missing"),
            (
                r#""building":"lumberjack","level":2"#,
                r#""building":"casino","level":2"#,
                "casino",
            ),
            (r#""level":2"#, r#""level":0"#, "level"),
            (r#""level":2"#, r#""level":41"#, "level"),
            (r#""timber":""#, r#""timber":"-"#, "decimal"),
            (
                r#""buildings":{"1,-1""#,
                r#""buildings":{"0,0""#,
                "wrong tile",
            ),
            (
                r#""buildings":{"1,-1""#,
                r#""buildings":{"4,0""#,
                "wrong tile",
            ),
        ] {
            assert!(save.contains(from), "`{from}` is not in {save}");
            let error = Game::load(real_data(), &save.replacen(from, to, 1)).unwrap_err();
            assert!(error.0.contains(problem), "{to}: {error}");
        }
    }
}
