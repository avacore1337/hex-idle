//! What to do with a save that can't be loaded, so that nobody loses what they
//! have earned. DESIGN.md section 4 describes it for players.
//!
//! Everything here reads one value at a time and goes on without those it can't
//! read, because the save may be damaged or from another version of the game.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::game::{Meta, Restart, Treasure};
use crate::save::check_meta;
use crate::tutorial::Progress;
use crate::{Amount, Effect, Game, GameData, LoadError, PerResource, Reason, generate};

/// Stored next to the save. Its fields never change their name or meaning, so
/// that every version of the game can read it. New ones may be added.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Lifeline {
    /// All that were ever earned, spent or not.
    relics: u32,
    gold: Amount,
    /// How often the player has set sail.
    sailed: u32,
    best_core_level: u32,
    /// Every map that the player has been on.
    maps: Vec<String>,
    /// Of the current run.
    map: String,
    seed: Option<u32>,
    /// What the current run has produced, with what it was given for a lost one.
    produced: PerResource<Amount>,
    /// Set sail already, so that `produced` is only what waits for the next run.
    at_shrine: bool,
}

/// The game to play, whatever the save was like.
#[derive(Clone, Debug)]
pub struct Opened {
    pub game: Game,
    /// `None` if the save was loaded as it is.
    pub rescued: Option<Rescued>,
}

/// What to tell the player about a game that couldn't be loaded.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Rescued {
    pub saved: Saved,
    /// Why the save can't be loaded. Empty for a refund.
    pub why: String,
    /// What there is to spend at the shrine now.
    pub relics: u32,
    pub gold: Amount,
    /// What the new run has on top of the usual, or will have.
    pub stock: PerResource<Amount>,
    /// Whether the player is at the shrine, and the new run hasn't started.
    pub at_shrine: bool,
    /// The lost run was on a map that has to be unlocked again.
    pub locked: Option<MissingMap>,
    /// Whether that is everything, as far as the game can know.
    pub complete: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Saved {
    /// Everything but the run.
    Upgrades,
    /// The upgrades are gone, and everything they cost is back.
    Relics,
    /// The same, but on purpose, because the shrine has changed.
    Refund,
    /// This is a new game.
    Nothing,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MissingMap {
    pub map: String,
    /// The name of the upgrade that unlocks it.
    pub upgrade: String,
}

/// What a save says about the player's progress, as far as it can be read.
struct Found {
    /// `None` if there is nothing about relics at all.
    line: Option<Lifeline>,
    complete: bool,
}

fn part<T: DeserializeOwned>(from: &Value, path: &str) -> Option<T> {
    T::deserialize(from.pointer(path)?).ok()
}

/// Like `part`, for what a save leaves out when there is nothing to say.
fn part_or_none<T: DeserializeOwned + Default>(from: &Value, path: &str) -> Option<T> {
    match from.pointer(path) {
        Some(_) => part(from, path),
        None => Some(T::default()),
    }
}

/// Those that can be read, and whether that is all of them. Another version may
/// not have had every resource.
fn amounts(from: &Value, path: &str) -> (PerResource<Amount>, bool) {
    let mut complete = from.pointer(path).is_some_and(Value::is_object);
    let mut all = PerResource::default();
    for (name, amount) in all.each_mut() {
        match part_or_none(from, &format!("{path}/{name}")) {
            Some(found) => *amount = found,
            None => complete = false,
        }
    }
    (all, complete)
}

impl Lifeline {
    fn treasure(&self) -> Treasure {
        Treasure {
            relics: self.relics,
            gold: self.gold,
        }
    }
}

impl Found {
    fn in_lifeline(text: &str) -> Option<Found> {
        let from: Value = serde_json::from_str(text).ok()?;
        let (produced, complete) = amounts(&from, "/produced");
        let line = Lifeline {
            relics: part(&from, "/relics")?,
            gold: part(&from, "/gold")?,
            sailed: part(&from, "/sailed").unwrap_or_default(),
            best_core_level: part(&from, "/best_core_level").unwrap_or_default(),
            maps: part(&from, "/maps").unwrap_or_default(),
            map: part(&from, "/map").unwrap_or_default(),
            seed: part(&from, "/seed"),
            produced,
            at_shrine: part(&from, "/at_shrine").unwrap_or_default(),
        };
        Some(Found {
            line: Some(line),
            complete,
        })
    }

    fn sailed(&self) -> u32 {
        self.line.as_ref().map_or(0, |line| line.sailed)
    }

    /// The lifeline knows best, unless a version that has none has stored the
    /// save after it. Nobody earns less over time, so the higher numbers count.
    fn or_newer(self, save: Found) -> Found {
        if save.sailed() <= self.sailed() {
            return self;
        }
        let (Some(old), Some(new)) = (&self.line, save.line) else {
            return self;
        };
        Found {
            line: Some(Lifeline {
                relics: new.relics.max(old.relics),
                gold: new.gold.max(old.gold),
                best_core_level: new.best_core_level.max(old.best_core_level),
                ..new
            }),
            complete: save.complete,
        }
    }

    fn in_save(data: &GameData, save: &Value) -> Found {
        let held: Option<u32> = part(save, "/meta/relics");
        let gold: Option<Amount> = part_or_none(save, "/meta/gold");
        let spent: Option<Treasure> = part_or_none(save, "/meta/spent");
        let upgrades: Option<BTreeMap<String, u16>> = part(save, "/meta/upgrades");
        let nothing = held.is_none() && upgrades.is_none() && spent.is_none_or(|s| s.is_empty());

        let known = |(id, &level): (&String, &u16)| {
            let upgrade = data.upgrades.get(id);
            upgrade.is_some_and(|upgrade| usize::from(level) <= upgrade.costs.len())
        };
        let priced = upgrades.as_ref().is_some_and(|all| all.iter().all(known));
        let paid = spent.is_some_and(|spent| !spent.is_empty() || priced);
        let mut meta = Meta {
            spent: spent.unwrap_or_default(),
            upgrades: upgrades.unwrap_or_default(),
            ..Meta::default()
        };
        meta.count_spent(data);
        let treasure = meta.spent.plus(Treasure {
            relics: held.unwrap_or_default(),
            gold: gold.unwrap_or_default(),
        });

        let restart: Option<Restart> = part(save, "/meta/restart");
        let waits = restart.filter(|restart| restart.waits);
        let ended: Option<bool> = part(save, "/run/ended");
        let (produced, all_produced) = match (&waits, ended) {
            (Some(restart), _) => (restart.stock.clone(), true),
            // It was sold or brought home.
            (None, Some(true)) => (PerResource::default(), true),
            (None, Some(false)) => amounts(save, "/run/total_produced"),
            (None, None) => (PerResource::default(), false),
        };
        let complete = held.is_some() && gold.is_some() && paid && all_produced;
        let revealed: BTreeMap<String, Value> = part(save, "/meta/revealed").unwrap_or_default();
        let line = Lifeline {
            relics: treasure.relics,
            gold: treasure.gold,
            sailed: part(save, "/meta/sailed").unwrap_or_default(),
            best_core_level: part(save, "/meta/best_core_level").unwrap_or_default(),
            maps: revealed.into_keys().collect(),
            map: match &waits {
                Some(restart) => restart.map.clone(),
                None => part(save, "/run/map_id").unwrap_or_default(),
            },
            seed: match &waits {
                Some(restart) => Some(restart.seed),
                // The next run is on another island.
                None if ended == Some(true) => None,
                None => part(save, "/run/seed"),
            },
            produced,
            at_shrine: waits.is_some() || ended == Some(true),
        };
        Found {
            line: (!nothing).then_some(line),
            complete,
        }
    }
}

/// Everything but the run, if the upgrades still work.
fn kept(data: &GameData, save: &Value) -> Option<Meta> {
    let meta = Meta {
        relics: part(save, "/meta/relics")?,
        gold: part_or_none(save, "/meta/gold")?,
        upgrades: part(save, "/meta/upgrades")?,
        spent: part_or_none(save, "/meta/spent")?,
        spent_to_win: part_or_none(save, "/meta/spent_to_win")?,
        sailed: part_or_none(save, "/meta/sailed")?,
        best_core_level: part_or_none(save, "/meta/best_core_level")?,
        refunds: part_or_none(save, "/meta/refunds")?,
        ..Meta::default()
    };
    check_meta(data, &meta).ok()?;
    (meta.upgrades.is_empty() || meta.refunds >= data.economy.refunds).then_some(meta)
}

/// A map that needs no upgrade. The data always has one.
fn open_map(data: &GameData) -> &str {
    let is_open = |id: &&String| {
        let mut upgrades = data.upgrades.values();
        !upgrades.any(|upgrade| matches!(&upgrade.effect, Effect::Map(map) if map == *id))
    };
    // Maps without a name are only for testing.
    let named = data.maps.iter().filter(|(_, spec)| spec.name.is_some());
    let mut open = named.map(|(id, _)| id).filter(is_open);
    let any = || data.maps.keys().find(is_open);
    open.next()
        .or_else(any)
        .expect("the data has a map that is open from the start")
}

impl Game {
    /// To store next to the save, for a version that can't read the save.
    pub fn lifeline(&self) -> String {
        let (meta, run) = (&self.state().meta, &self.state().run);
        let earned = meta.spent.plus(Treasure {
            relics: meta.relics,
            gold: meta.gold,
        });
        let waits = meta.restart.as_ref().filter(|restart| restart.waits);
        let produced = match waits {
            Some(restart) => restart.stock.clone(),
            None if run.ended => PerResource::default(),
            None => run.total_produced.clone(),
        };
        let line = Lifeline {
            relics: earned.relics,
            gold: earned.gold,
            sailed: meta.sailed,
            best_core_level: meta.best_core_level,
            maps: meta.revealed.keys().cloned().collect(),
            map: run.map_id.clone(),
            seed: (waits.is_some() || !run.ended).then_some(run.seed),
            produced,
            at_shrine: run.ended,
        };
        serde_json::to_string(&line).expect("it has no maps, so nothing here can fail")
    }

    /// Loads a save, or saves as much of it as possible: everything but the
    /// run, or else everything that was ever earned, or else nothing.
    pub fn open(data: impl Into<Arc<GameData>>, save: &str, lifeline: Option<&str>) -> Opened {
        let data = data.into();
        let why = match Game::load(data.clone(), save) {
            Ok(game) if game.state().meta.refunds >= data.economy.refunds => {
                return Opened {
                    game,
                    rescued: None,
                };
            }
            // Nothing to give back.
            Ok(game) if game.state().meta.upgrades.is_empty() => {
                let mut state = game.state().clone();
                state.meta.refunds = data.economy.refunds;
                return Opened {
                    game: Game::from_state(data, state),
                    rescued: None,
                };
            }
            Ok(game) => return game.refund(),
            Err(LoadError(why)) => why,
        };
        let save: Value = serde_json::from_str(save).unwrap_or_default();
        let line = lifeline.and_then(Found::in_lifeline);
        let found = Found::in_save(&data, &save);

        if let Some(meta) = kept(&data, &save) {
            // Another number means that it is about another run.
            let line = line.filter(|line| line.sailed() == meta.sailed);
            let Found { line, complete } = line.unwrap_or(found);
            let line = line.unwrap_or_default();
            return new_run(data, &save, meta, line, Saved::Upgrades, why, complete);
        }
        let Found { line, complete } = match line {
            Some(line) => line.or_newer(found),
            None => found,
        };
        match line {
            Some(line) => give_back(data, &save, line, Saved::Relics, why, complete),
            None => {
                let map = open_map(&data).to_owned();
                let seed = data.maps[&map].seed;
                let game = Game::new(data, &map, seed).expect("the map is from the data");
                Opened {
                    game,
                    rescued: Some(Rescued {
                        saved: Saved::Nothing,
                        why,
                        relics: 0,
                        gold: Amount::ZERO,
                        stock: PerResource::default(),
                        at_shrine: false,
                        locked: None,
                        complete: false,
                    }),
                }
            }
        }
    }

    /// Takes all upgrades away and gives back what they cost. The run starts
    /// over, because it may not work without them.
    pub fn refund(&self) -> Opened {
        let save = serde_json::from_str(&self.save()).expect("it was just written");
        let line = serde_json::from_str(&self.lifeline()).expect("it was just written");
        let data = self.shared_data();
        give_back(data, &save, line, Saved::Refund, String::new(), true)
    }
}

fn give_back(
    data: Arc<GameData>,
    save: &Value,
    line: Lifeline,
    saved: Saved,
    why: String,
    complete: bool,
) -> Opened {
    let meta = Meta {
        relics: line.relics,
        gold: line.gold,
        sailed: line.sailed,
        best_core_level: line.best_core_level,
        ..Meta::default()
    };
    // Someone in their first run has lost nothing but the run.
    let saved = if line.treasure().is_empty() {
        Saved::Upgrades
    } else {
        saved
    };
    new_run(data, save, meta, line, saved, why, complete)
}

/// Starts again on the same map, with what the lost run had produced. If there
/// are relics to spend first, that waits at the shrine.
fn new_run(
    data: Arc<GameData>,
    save: &Value,
    mut meta: Meta,
    line: Lifeline,
    saved: Saved,
    why: String,
    complete: bool,
) -> Opened {
    meta.refunds = data.economy.refunds;
    meta.cheated = part(save, "/meta/cheated").unwrap_or_default();
    let ticks: Option<u64> = part(save, "/run/tick");
    let before: Option<u64> = part(save, "/meta/played");
    // The lost run counts too.
    meta.played = before
        .unwrap_or(0)
        .saturating_add(ticks.unwrap_or(0))
        .min(1 << 60);
    meta.won = part(save, "/meta/won");
    meta.scouts_wait = part(save, "/meta/scouts_wait").unwrap_or_default();
    let tutorial = save.get("meta").map(|meta| part_or_none(meta, "/tutorial"));
    meta.tutorial = tutorial.flatten().unwrap_or_else(|| Progress {
        // Not from the first step again after many runs.
        off: line.sailed > 0,
        ..Progress::default()
    });
    let been_on = line.maps.into_iter().map(|map| (map, BTreeSet::new()));
    meta.revealed = part(save, "/meta/revealed").unwrap_or_else(|| been_on.collect());

    let waits = line.at_shrine || saved != Saved::Upgrades;
    let (map, seed) = if data.maps.contains_key(&line.map) {
        (line.map, line.seed)
    } else {
        (open_map(&data).to_owned(), None)
    };
    let spec = &data.maps[&map];
    let seed = seed.filter(|seed| spec.uses(*seed));
    // At the shrine, the next run would be on the next island.
    let seed = seed.unwrap_or_else(|| spec.seed_after(meta.sailed));
    meta.restart = Some(Restart {
        map: map.clone(),
        seed,
        stock: line.produced.clone(),
        waits,
    });
    let (layout, given) = (generate(spec, seed), spec.start.clone());
    let game = Game::on_map(data.clone(), &map, seed, layout, given, meta);

    let locked = match game.check_map(&map) {
        Err(Reason::Locked { upgrade }) if waits => Some(MissingMap {
            map: data.maps[&map].name.clone().unwrap_or(map),
            upgrade: data.upgrades[&upgrade].name.clone(),
        }),
        _ => None,
    };
    let meta = &game.state().meta;
    let rescued = Rescued {
        saved,
        why,
        relics: meta.relics,
        gold: meta.gold,
        stock: line.produced,
        at_shrine: waits,
        locked,
        complete,
    };
    Opened {
        game,
        rescued: Some(rescued),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::LazyLock;

    use serde_json::json;

    use super::*;
    use crate::game::tests::{played, test_data};
    use crate::{Action, Replay};

    /// Read only once, because one of the tests opens hundreds of saves.
    static DATA: LazyLock<Arc<GameData>> = LazyLock::new(|| test_data().into());

    fn amount(text: &str) -> Amount {
        Amount::parse(text).unwrap()
    }

    /// The fourth run of someone who paid more for the upgrades than they cost today.
    fn fourth_run() -> Game {
        let mut state = played().state().clone();
        state.meta.relics = 5;
        state.meta.gold = amount("2.5");
        state.meta.upgrades = BTreeMap::from([("smelter".into(), 1), ("more_stone".into(), 2)]);
        state.meta.spent = Treasure {
            relics: 9,
            gold: amount("7"),
        };
        state.meta.sailed = 3;
        state.meta.best_core_level = 1;
        state.meta.scouts_wait = true;
        state.run.start = state.meta.clone();
        state.run.start.revealed = BTreeMap::new();
        Game::from_state(test_data().into(), state)
    }

    fn earned(game: &Game) -> Treasure {
        let meta = &game.state().meta;
        meta.spent.plus(Treasure {
            relics: meta.relics,
            gold: meta.gold,
        })
    }

    fn broken(game: &Game, path: &str, value: Value) -> String {
        let mut save: Value = serde_json::from_str(&game.save()).unwrap();
        *save.pointer_mut(path).expect(path) = value;
        save.to_string()
    }

    /// Opens a save that must be broken, and checks what holds for every rescue.
    #[track_caller]
    fn rescue(save: &str, lifeline: Option<&str>) -> (Game, Rescued) {
        let Opened { game, rescued } = Game::open(DATA.clone(), save, lifeline);
        let loaded = Game::load(DATA.clone(), &game.save()).unwrap();
        assert_eq!(loaded.state(), game.state());
        assert_eq!(loaded.lifeline(), game.lifeline());
        assert_replays(&game);
        (game, rescued.expect("the save is broken"))
    }

    #[track_caller]
    fn assert_replays(game: &Game) {
        let replay = Replay::from_json(&game.replay().to_json()).unwrap();
        assert!(replay.matches(&replay.play(DATA.clone()).unwrap()));
    }

    fn start_run(game: &mut Game) {
        let map = "first".to_owned();
        game.dispatch(Action::StartRun { map }).unwrap();
        assert_replays(game);
    }

    fn usual_stock(game: &Game) -> PerResource<Amount> {
        let own = &game.data().economy.starting_stock;
        own.plus(&game.bonuses().starting_stock)
    }

    #[test]
    fn a_whole_save_is_loaded_as_it_is() {
        let game = fourth_run();
        for lifeline in [Some(&*game.lifeline()), Some("broken"), Some("{}"), None] {
            let opened = Game::open(test_data(), &game.save(), lifeline);
            assert_eq!(opened.rescued, None);
            assert_eq!(opened.game.state(), game.state());
            assert_eq!(opened.game.lifeline(), game.lifeline());
        }
    }

    #[test]
    fn a_broken_run_costs_only_the_run() {
        let game = fourth_run();
        let produced = game.total_produced();
        for (path, value) in [
            ("/run/core_level", json!(0)),
            ("/run/map", json!({})),
            ("/run/steps", json!("lost")),
            ("/run/start", Value::Null),
            ("/version", json!(5)),
            ("/version", json!(3)),
        ] {
            let save = broken(&game, path, value);
            for lifeline in [Some(&*game.lifeline()), Some("broken"), None] {
                let (new, rescued) = rescue(&save, lifeline);
                assert_eq!(rescued.saved, Saved::Upgrades, "{path}");
                assert!(rescued.complete && !rescued.at_shrine, "{path}");
                assert_eq!(rescued.stock, *produced);
                let (before, after) = (&game.state().meta, &new.state().meta);
                assert_eq!(after.upgrades, before.upgrades);
                assert_eq!((after.relics, after.sailed), (5, 3));
                assert!(after.scouts_wait && game.refund().game.state().meta.scouts_wait);
                assert_eq!(earned(&new), earned(&game));
                assert_eq!(*new.stock(), usual_stock(&new).plus(produced));
                assert_eq!((new.map_id(), new.seed(), new.tick()), ("first", 1, 0));
            }
        }
    }

    /// Whatever breaks, relics and gold are neither lost nor counted twice.
    #[test]
    fn every_part_of_a_save_can_break() {
        fn paths(value: &Value, path: &str, depth: u32, all: &mut Vec<String>) {
            all.push(path.to_owned());
            if let (Value::Object(parts), 1..) = (value, depth) {
                for (name, part) in parts {
                    paths(part, &format!("{path}/{name}"), depth - 1, all);
                }
            }
        }
        let game = fourth_run();
        let mut all = Vec::new();
        let save = serde_json::from_str(&game.save()).unwrap();
        paths(&save, "", 3, &mut all);
        assert!(all.len() > 30, "{all:?}");
        for path in all {
            for value in [Value::Null, json!(-1), json!("?"), json!(["?"])] {
                let save = broken(&game, &path, value);
                let (new, rescued) = rescue(&save, Some(&game.lifeline()));
                assert_eq!(earned(&new), earned(&game), "{path}");
                assert!(rescued.complete, "{path}");
                assert_eq!(rescued.stock, *game.total_produced(), "{path}");
                // And again.
                let save = broken(&new, "/run", Value::Null);
                let (new, rescued) = rescue(&save, Some(&new.lifeline()));
                assert_eq!(earned(&new), earned(&game), "{path}");
                assert_eq!(rescued.stock, *game.total_produced(), "{path}");
            }
        }
    }

    #[test]
    fn without_its_upgrades_all_relics_come_back() {
        let game = fourth_run();
        let produced = game.total_produced();
        let upgrades = json!({ "luck": 1, "smelter": 1 });
        let lost = broken(&game, "/meta/upgrades", upgrades);
        let line = game.lifeline();
        for (save, lifeline) in [
            (&*lost, Some(&*line)),
            (&*lost, None),
            (r#"{"version":4,"me"#, Some(&*line)),
            ("", Some(&*line)),
        ] {
            let (mut new, rescued) = rescue(save, lifeline);
            assert_eq!(rescued.saved, Saved::Relics);
            assert!(rescued.complete && rescued.at_shrine);
            assert_eq!((rescued.relics, rescued.gold), (14, amount("9.5")));
            let meta = &new.state().meta;
            assert!(meta.upgrades.is_empty());
            assert_eq!((meta.sailed, meta.best_core_level), (3, 1));

            // The run waits until the relics are spent, also if it breaks again.
            let upgrade = "supplies".to_owned();
            new.dispatch(Action::BuyUpgrade { upgrade }).unwrap();
            assert_eq!(earned(&new), earned(&game));
            let save = broken(&new, "/run", Value::Null);
            let (mut new, rescued) = rescue(&save, Some(&new.lifeline()));
            assert_eq!(rescued.saved, Saved::Upgrades);
            assert!(rescued.at_shrine);
            assert_eq!(rescued.stock, *produced);
            start_run(&mut new);
            assert_eq!(*new.stock(), usual_stock(&new).plus(produced));
            assert_eq!(new.state().meta.restart, None);

            // What comes in after that counts too.
            new.advance(1000);
            let save = broken(&new, "/run/core_level", json!(0));
            let expected = new.total_produced();
            assert_ne!(expected, produced);
            for lifeline in [Some(&*new.lifeline()), None] {
                assert_eq!(rescue(&save, lifeline).1.stock, *expected);
            }
        }
    }

    #[test]
    fn taking_back_upgrades_changes_nothing_about_what_was_earned() {
        let mut state = fourth_run().state().clone();
        state.run.ended = true;
        let mut game = Game::from_state(test_data().into(), state);
        let (before, line) = (earned(&game), game.lifeline());
        game.dispatch(Action::ResetUpgrades).unwrap();
        assert_eq!(earned(&game), before);
        assert_eq!(game.lifeline(), line);
        let save = broken(&game, "/run/core_level", json!(0));
        assert_eq!(earned(&rescue(&save, None).0), before);
    }

    #[test]
    fn a_run_that_is_over_gives_nothing_again() {
        let game = fourth_run();
        let mut state = game.state().clone();
        state.run.ended = true;
        state.meta.sailed = 4;
        let ended = Game::from_state(test_data().into(), state);
        let save = broken(&ended, "/run/core_level", json!(0));
        // The second one is from before setting sail, so about another run.
        for lifeline in [Some(&*ended.lifeline()), Some(&*game.lifeline()), None] {
            let (mut new, rescued) = rescue(&save, lifeline);
            assert!(rescued.at_shrine);
            assert_eq!(rescued.stock, PerResource::default());
            start_run(&mut new);
            assert_eq!(*new.stock(), usual_stock(&new));
        }
    }

    #[test]
    fn after_a_run_that_is_over_comes_the_next_island() {
        let mut data = test_data();
        data.maps.get_mut("first").unwrap().later_seeds = vec![5, 6, 7, 8];
        let data = Arc::new(data);
        for (is_over, seed) in [(true, 8), (false, 7)] {
            let mut state = fourth_run().state().clone();
            state.run.seed = 7;
            state.run.ended = is_over;
            state.meta.sailed = if is_over { 4 } else { 3 };
            let old = Game::from_state(data.clone(), state);
            let save = broken(&old, "/run/core_level", json!(0));
            for lifeline in [Some(&*old.lifeline()), None] {
                let mut new = Game::open(data.clone(), &save, lifeline).game;
                if is_over {
                    let map = "first".to_owned();
                    new.dispatch(Action::StartRun { map }).unwrap();
                }
                assert_eq!(new.seed(), seed);
            }
        }
    }

    #[test]
    fn the_first_run_starts_over_without_the_shrine() {
        let game = played();
        let (new, rescued) = rescue("", Some(&game.lifeline()));
        assert_eq!(rescued.saved, Saved::Upgrades);
        assert!(!new.state().run.ended);
        assert_eq!(rescued.stock, *game.total_produced());
    }

    #[test]
    fn older_saves_count_what_the_upgrades_cost_today() {
        let game = fourth_run();
        let mut old: Value = serde_json::from_str(&game.save()).unwrap();
        old["meta"].as_object_mut().unwrap().remove("spent");
        let loaded = Game::load(test_data(), &old.to_string()).unwrap();
        // 1 for the smelter, and 1 and 1 for two levels of stone.
        assert_eq!(loaded.state().meta.spent.relics, 3);
        assert_eq!(loaded.state_hash(), game.state_hash());

        // Nobody knows the price of what no longer exists, and it says so.
        old["meta"]["upgrades"]["luck"] = json!(1);
        let (_, rescued) = rescue(&old.to_string(), None);
        assert_eq!(rescued.relics, 8);
        assert!(!rescued.complete);
    }

    /// Someone may have played on in a version that has no lifeline.
    #[test]
    fn an_old_lifeline_takes_nothing_away() {
        let game = fourth_run();
        let mut state = game.state().clone();
        state.meta.sailed = 6;
        state.meta.relics = 30;
        state.meta.gold = Amount::ZERO;
        let later = Game::from_state(test_data().into(), state);
        let save = broken(&later, "/meta/upgrades", json!({ "luck": 1 }));
        let (new, rescued) = rescue(&save, Some(&game.lifeline()));
        assert_eq!((rescued.relics, rescued.gold), (39, amount("9.5")));
        assert_eq!(new.state().meta.sailed, 6);
    }

    #[test]
    fn says_when_a_part_is_missing() {
        let game = fourth_run();
        let mut save: Value = serde_json::from_str(&game.save()).unwrap();
        save["run"]["total_produced"]["stone"] = json!("?");
        let (_, rescued) = rescue(&save.to_string(), None);
        assert!(!rescued.complete);
        assert_eq!(rescued.stock.timber, game.total_produced().timber);
        assert!(rescue(&save.to_string(), Some(&game.lifeline())).1.complete);

        let mut line: Value = serde_json::from_str(&game.lifeline()).unwrap();
        line.as_object_mut().unwrap().remove("produced");
        assert!(!rescue("", Some(&line.to_string())).1.complete);

        let mut old: Value = serde_json::from_str(&game.save()).unwrap();
        old["meta"].as_object_mut().unwrap().remove("spent");
        old["meta"]["upgrades"]["smelter"] = json!(2);
        assert!(!rescue(&old.to_string(), None).1.complete);
    }

    #[test]
    fn a_new_shrine_gives_everything_back_once() {
        let game = fourth_run();
        let mut data = test_data();
        data.economy.refunds = 1;
        let opened = Game::open(data.clone(), &game.save(), None);
        let rescued = opened.rescued.unwrap();
        assert_eq!(rescued.saved, Saved::Refund);
        assert_eq!((rescued.relics, rescued.gold), (14, amount("9.5")));
        assert_eq!(rescued.stock, *game.total_produced());
        let again = Game::open(data.clone(), &opened.game.save(), None);
        assert_eq!(again.rescued, None);

        // Without upgrades there is nothing to give back, and the run goes on.
        let first = Game::open(data.clone(), &played().save(), None);
        assert_eq!(first.rescued, None);
        assert_eq!(first.game.state().run, played().state().run);
        assert_eq!(first.game.state().meta.refunds, 1);
        assert_eq!(first.game.state_hash(), played().state_hash());
        let new = Game::new(data, "first", 1).unwrap();
        assert_eq!(new.state().meta.refunds, 1);
    }

    #[test]
    fn says_when_nothing_is_left() {
        for (save, lifeline) in [("hello", None), ("hello", Some("{}")), ("{}", Some("[]"))] {
            let (game, rescued) = rescue(save, lifeline);
            assert_eq!(rescued.saved, Saved::Nothing);
            assert!(!rescued.why.is_empty());
            let new = Game::new(test_data(), "first", 1).unwrap();
            assert_eq!(game.state(), new.state());
        }
    }

    #[test]
    fn a_lifeline_can_be_from_another_version() {
        let text = r#"{"relics":7,"gold":"0","map":"gone","seed":3,"new":[1],
            "produced":{"timber":"12","amber":"5"}}"#;
        let (game, rescued) = rescue("", Some(text));
        assert_eq!(rescued.relics, 7);
        assert_eq!(rescued.stock.timber, amount("12"));
        assert_eq!((game.map_id(), game.seed()), ("first", 1));
    }
}
