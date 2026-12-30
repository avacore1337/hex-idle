//! Saves and replays, as JSON. `export` turns saves into text for players.

use std::collections::BTreeSet;
use std::fmt;
use std::sync::Arc;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::game::{Meta, State, Treasure};
use crate::tutorial::Progress;
use crate::{Action, Game, GameData, Hex, Map};

/// Raise this when the format changes. Older ones aren't read in full, but
/// `rescue` still gets the relics out of them.
const SAVE_VERSION: u32 = 4;
const REPLAY_VERSION: u32 = 3;

/// A year. Playing a damaged replay must not take forever.
const MAX_REPLAY_TICKS: u64 = 365 * 24 * 60 * 60 * 10;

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
    /// The upgrades and relics that the run started with.
    pub(crate) start: Meta,
    pub map: String,
    pub seed: u32,
    /// Included so that changing `maps.toml` can't break it.
    pub layout: Map,
    /// The land that the run started with.
    pub given: BTreeSet<Hex>,
    pub steps: Vec<Step>,
    /// When the replay ends.
    pub ticks: u64,
    /// The state hash at the end, in hexadecimal.
    pub state_hash: String,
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

    pub fn load(data: impl Into<Arc<GameData>>, text: &str) -> Result<Game, LoadError> {
        let data = data.into();
        let state: State = from_json(SAVE_VERSION, text)?;
        check_state(&data, &state)?;
        Ok(Game::from_state(data, state))
    }

    /// Without what the rules of a run don't depend on: the tutorial, and what
    /// is only there to give relics back.
    fn save_for_hash(&self) -> String {
        let mut state = self.state().clone();
        for meta in [&mut state.meta, &mut state.run.start] {
            meta.tutorial = Progress::default();
            meta.spent = Treasure::default();
            meta.spent_to_win = Treasure::default();
            meta.refunds = 0;
        }
        to_json(SAVE_VERSION, &state)
    }

    /// Changes whenever anything in the rules' state does. The same on every platform.
    /// In hexadecimal, because JavaScript numbers can't hold it.
    pub fn state_hash(&self) -> String {
        // FNV-1a, written out so that no library update can change it.
        // Without food and gold it is the same as before there were any, so
        // that older replays still prove that the rules haven't changed.
        let hash = self
            .save_for_hash()
            .replace(r#","food":"0""#, "")
            .replace(r#","gold":"0""#, "")
            .bytes()
            .fold(0xCBF2_9CE4_8422_2325, |hash, byte| {
                (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01B3)
            });
        format!("{hash:016x}")
    }

    /// The current run so far.
    pub fn replay(&self) -> Replay {
        let run = &self.state().run;
        Replay {
            start: run.start.clone(),
            map: run.map_id.clone(),
            seed: run.seed,
            layout: Map::clone(&run.map),
            given: run.given.clone(),
            steps: run.steps.clone(),
            ticks: run.tick,
            state_hash: self.state_hash(),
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

    /// Plays every step. If the rules or numbers have changed since it was
    /// made, a step may be impossible, which is an error, or the end may
    /// differ, which [`Replay::matches`] tells.
    pub fn play(&self, data: impl Into<Arc<GameData>>) -> Result<Game, LoadError> {
        let data = data.into();
        if self.ticks > MAX_REPLAY_TICKS {
            return Err(LoadError("the replay is longer than a year".into()));
        }
        if let Some(late) = self.steps.iter().find(|step| step.tick > self.ticks) {
            return Err(LoadError(format!("tick {} is out of order", late.tick)));
        }
        check_layout(&data, &self.layout)?;
        check_given(&self.given, &self.layout)?;
        check_meta(&data, &self.start)?;
        let (layout, start) = (self.layout.clone(), self.start.clone());
        let mut game = Game::on_map(
            data,
            &self.map,
            self.seed,
            layout,
            self.given.clone(),
            start,
        );
        for (index, step) in self.steps.iter().enumerate() {
            advance_to(&mut game, step.tick)?;
            if matches!(step.action, Action::StartRun { .. }) {
                return Err(LoadError("a replay can't start another run".into()));
            }
            game.dispatch(step.action.clone())
                .map_err(|reason| LoadError(format!("step {index} isn't possible: {reason:?}")))?;
        }
        advance_to(&mut game, self.ticks)?;
        Ok(game)
    }

    /// Whether `game`, the result of playing this, ended as it did originally.
    pub fn matches(&self, game: &Game) -> bool {
        game.state_hash() == self.state_hash
    }
}

fn advance_to(game: &mut Game, tick: u64) -> Result<(), LoadError> {
    while game.tick() != tick {
        if game.state().run.ended {
            return Err(LoadError(format!("tick {tick} is after the run's end")));
        }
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

fn from_json<T: DeserializeOwned>(current: u32, text: &str) -> Result<T, LoadError> {
    let unreadable = |e| LoadError(format!("can't read this: {e}"));
    let header: Header = serde_json::from_str(text).map_err(unreadable)?;
    match header.version {
        version if version == current => serde_json::from_str(text).map_err(unreadable),
        version => {
            let age = if version > current {
                "a newer"
            } else {
                "an older"
            };
            Err(LoadError(format!(
                "made by {age} version of the game (format {version}, this one reads {current})"
            )))
        }
    }
}

/// The released game doesn't know cheats, but goes on with a save from a dev
/// build. Only the replay of that run is no longer complete.
#[cfg(not(feature = "dev"))]
pub(crate) fn steps_without_cheats<'de, D: serde::Deserializer<'de>>(
    from: D,
) -> Result<Vec<Step>, D::Error> {
    let steps = Vec::<serde_json::Value>::deserialize(from)?;
    steps
        .into_iter()
        .filter(|step| step.pointer("/action/type").and_then(|t| t.as_str()) != Some("cheat"))
        .map(|step| serde_json::from_value(step).map_err(serde::de::Error::custom))
        .collect()
}

fn check(ok: bool, problem: &str) -> Result<(), LoadError> {
    if ok {
        Ok(())
    } else {
        Err(LoadError(format!("damaged: {problem}")))
    }
}

fn check_layout(data: &GameData, layout: &Map) -> Result<(), LoadError> {
    check(layout.contains_key(&Hex::CENTRE), "the map has no centre")?;
    let known = |terrain| data.terrain.contains_key(terrain);
    check(layout.values().all(known), "unknown terrain")?;
    let limit = data.tables.claim.timber.len();
    let land = layout.values().filter(|id| !data.terrain[*id].blocked);
    check(land.count() <= limit, "the map is too large")
}

fn check_given(given: &BTreeSet<Hex>, layout: &Map) -> Result<(), LoadError> {
    let fits = |tile: &Hex| layout.contains_key(tile) && *tile != Hex::CENTRE;
    check(given.iter().all(fits), "started with impossible land")
}

pub(crate) fn check_meta(data: &GameData, meta: &Meta) -> Result<(), LoadError> {
    for (id, &level) in &meta.upgrades {
        let upgrade = data.upgrades.get(id);
        let upgrade = upgrade.ok_or_else(|| LoadError(format!("damaged: unknown upgrade {id}")))?;
        check(
            (1..=upgrade.costs.len()).contains(&usize::from(level)),
            "impossible upgrade level",
        )?;
    }
    Ok(())
}

/// A save can be edited or damaged, and the game relies on all of this.
fn check_state(data: &GameData, state: &State) -> Result<(), LoadError> {
    let run = &state.run;
    check_layout(data, &run.map)?;
    check_meta(data, &state.meta)?;
    check_given(&run.given, &run.map)?;
    check(run.owned.contains(&Hex::CENTRE), "the core is missing")?;
    check(
        run.given.is_subset(&run.owned),
        "the land at the start is missing",
    )?;
    let levels = 1..=data.economy.core_levels.len();
    check(
        levels.contains(&usize::from(run.core_level)),
        "impossible core level",
    )?;
    let on_map = |tile| run.map.contains_key(tile);
    check(run.owned.iter().all(on_map), "owned tile outside the map")?;
    let revealed = state.meta.revealed.get(&run.map_id);
    let revealed = revealed.ok_or_else(|| LoadError("damaged: nothing revealed".into()))?;
    check(revealed.iter().all(on_map), "revealed tile outside the map")?;
    check(run.owned.is_subset(revealed), "owned tile isn't revealed")?;
    for tile in &run.claimed_ruins {
        let terrain = run.map.get(tile).and_then(|id| data.terrain.get(id));
        check(
            run.owned.contains(tile) && terrain.is_some_and(|t| t.ruins.is_some()),
            "claimed ruins where there are none",
        )?;
    }
    for (tile, placed) in &run.buildings {
        check(
            run.owned.contains(tile) && *tile != Hex::CENTRE,
            "building on the wrong tile",
        )?;
        let table = data.tables.buildings.get(&placed.building);
        let table = table
            .ok_or_else(|| LoadError(format!("damaged: unknown building {}", placed.building)))?;
        let levels = 1..=table.upgrade.timber.len();
        check(
            levels.contains(&usize::from(placed.level)),
            "impossible building level",
        )?;
    }
    let problem = Game::scouts_problem(data, run);
    check(problem.is_none(), problem.unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::tests::{played, test_data};

    #[test]
    fn loading_gives_back_the_same_game() {
        let mut game = played();
        let mut loaded = Game::load(test_data(), &game.save()).unwrap();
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
        assert_eq!(replay.play(test_data()).unwrap().state(), game.state());
    }

    #[test]
    fn a_later_run_can_be_replayed_with_what_it_started_with() {
        let mut game = played();
        game.dispatch(Action::SetSail).unwrap();
        let replay = game.replay();
        assert!(replay.matches(&replay.play(test_data()).unwrap()));
        let map = "first".to_owned();
        game.dispatch(Action::StartRun { map }).unwrap();
        let mut state = game.state().clone();
        state.meta.upgrades.insert("smelter".to_owned(), 1);
        state.run.start = state.meta.clone();
        let mut game = Game::from_state(test_data().into(), state);
        game.advance(500);
        let replay = game.replay();
        assert!(replay.steps.is_empty());
        let end = replay.play(test_data()).unwrap();
        assert_eq!(end.state(), game.state());
    }

    #[test]
    fn a_replay_ends_with_its_run() {
        let mut game = played();
        game.dispatch(Action::SetSail).unwrap();
        let mut replay = game.replay();
        replay.ticks += 1;
        let error = replay.play(test_data()).unwrap_err();
        assert!(error.0.contains("after the run's end"), "{error}");
        let map = "first".to_owned();
        let (tick, action) = (replay.steps[0].tick, Action::StartRun { map });
        replay.steps.insert(0, Step { tick, action });
        assert!(
            replay
                .play(test_data())
                .unwrap_err()
                .0
                .contains("another run")
        );
    }

    #[test]
    fn impossible_replays_are_errors() {
        let mut replay = played().replay();
        replay.steps[0].tick = 0;
        assert_eq!(replay.steps[1].tick, 1377);
        let error = replay.play(test_data()).unwrap_err();
        assert!(error.0.contains("step 0 isn't possible"), "{error}");

        let mut replay = played().replay();
        replay.ticks = 1;
        let error = replay.play(test_data()).unwrap_err();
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
        let load = |text: &str| Game::load(test_data(), text).unwrap_err().0;
        assert!(load("hello").contains("can't read this"));
        assert!(load("{}").contains("missing field `version`"));
        assert!(load(r#"{"version":4}"#).contains("missing field"));
        assert!(load(r#"{"version":99}"#).contains("newer version"));
        assert!(load(r#"{"version":1}"#).contains("older version"));
    }

    #[test]
    fn refuses_damaged_saves() {
        let save = played().save();
        for (from, to, problem) in [
            (r#""0,0":"plains""#, r#""0,0":"lava""#, "unknown terrain"),
            (r#""0,0":"plains","#, "", "no centre"),
            (r#""1,-1":"forest","#, "", "outside the map"),
            (r#""owned":["0,0","#, r#""owned":["#, "core is missing"),
            (
                r#""building":"lumberjack","level":2"#,
                r#""building":"casino","level":2"#,
                "casino",
            ),
            (r#""given":["#, r#""given":["0,0""#, "impossible land"),
            (r#""given":["#, r#""given":["-1,0""#, "start is missing"),
            (r#""core_level":1"#, r#""core_level":0"#, "core level"),
            (r#""core_level":1"#, r#""core_level":2"#, "core level"),
            (
                r#""claimed_ruins":["#,
                r#""claimed_ruins":["1,-1""#,
                "claimed ruins",
            ),
            (r#""level":2"#, r#""level":0"#, "level"),
            (r#""level":2"#, r#""level":41"#, "level"),
            (r#""timber":""#, r#""timber":"-"#, "decimal"),
            (
                r#""upgrades":{"#,
                r#""upgrades":{"luck":1"#,
                "unknown upgrade",
            ),
            (
                r#""upgrades":{"#,
                r#""upgrades":{"smelter":2"#,
                "upgrade level",
            ),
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
            let error = Game::load(test_data(), &save.replacen(from, to, 1)).unwrap_err();
            assert!(error.0.contains(problem), "{to}: {error}");
        }
    }

    /// Maps get tuned and renamed, but runs on them must go on.
    #[test]
    fn changing_the_maps_breaks_nothing() {
        let game = played();
        let mut data = test_data();
        let mut spec = data.maps.remove("first").unwrap();
        spec.rings.clear();
        data.maps.insert("renamed".to_owned(), spec);
        let loaded = Game::load(data.clone(), &game.save()).unwrap();
        assert_eq!(loaded.view(), game.view());
        let replay = loaded.replay();
        assert!(replay.matches(&replay.play(data).unwrap()));
    }

    #[test]
    fn notices_when_the_numbers_have_changed() {
        let replay = played().replay();
        let mut data = test_data();
        data.economy.core_income_per_second = data
            .economy
            .core_income_per_second
            .map(|a| a.saturating_add(a));
        assert!(!replay.matches(&replay.play(data).unwrap()));
    }

    #[test]
    fn endless_replays_are_refused() {
        let mut replay = played().replay();
        replay.ticks = u64::MAX;
        assert!(replay.play(test_data()).unwrap_err().0.contains("a year"));
    }
}
