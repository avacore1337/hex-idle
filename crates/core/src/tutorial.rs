//! What a new player is told, one step at a time. The steps are data; this
//! decides which one it is and when it is done.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::data::from_toml;
use crate::{Action, DataError, Game, GameData, Hex};

/// `tutorial.toml`, which explains the fields.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tutorial {
    pub steps: Vec<TutorialStep>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TutorialStep {
    pub id: String,
    pub title: String,
    pub text: String,
    /// Makes this a hint.
    pub when: Option<Goal>,
    /// Only hints can go without.
    pub goal: Option<Goal>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Goal {
    Build(BuildGoal),
    AnyBuilding(u16),
    Land(u32),
    CoreLevel(u16),
    Ruins(u32),
    Sailed(u32),
    Upgrade(String),
    /// All of them, in any order.
    Upgrades(Vec<String>),
    NewRun(u32),
    Map(String),
    Full,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BuildGoal {
    pub building: String,
    #[serde(default = "one")]
    pub count: u32,
    #[serde(default = "one_level")]
    pub level: u16,
}

fn one() -> u32 {
    1
}

fn one_level() -> u16 {
    1
}

/// Kept from run to run.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Progress {
    /// Ids of steps.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub(crate) done: BTreeSet<String>,
    /// Hidden by the player. What they do still counts.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) off: bool,
}

impl Progress {
    pub(crate) fn is_new(&self) -> bool {
        *self == Progress::default()
    }
}

/// What to show now.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TutorialView {
    /// Whether the player wants to see it.
    pub on: bool,
    /// Also while it is off. `None` if there is nothing to say now.
    pub step: Option<StepView>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct StepView {
    pub id: String,
    pub title: String,
    pub text: String,
    /// Which one it is, and how many there are. `None` for hints, which can be
    /// clicked away instead.
    pub number: Option<(usize, usize)>,
    /// How much of the goal is done, and how much it takes.
    pub progress: Option<(u32, u32)>,
    /// The kind of action that helps, such as `build`, as in [`Action`].
    pub action: Option<&'static str>,
    /// Which building or upgrades that is about. Empty if it is any.
    pub what: Vec<String>,
    /// Where on the map it can be done, whether or not it is affordable.
    pub tiles: Vec<Hex>,
}

impl Goal {
    /// Whether it can only be reached at the shrine.
    fn is_for_the_shrine(&self) -> bool {
        matches!(self, Goal::NewRun(_)) || !self.upgrades().is_empty()
    }

    fn action(&self, game: &Game) -> Option<&'static str> {
        match self {
            Goal::Build(goal) if game.best_of(goal).is_some() => Some("upgrade"),
            Goal::Build(_) => Some("build"),
            Goal::AnyBuilding(_) | Goal::CoreLevel(_) => Some("upgrade"),
            Goal::Land(_) => Some("claim"),
            Goal::Ruins(_) => Some("claim_ruins"),
            Goal::Sailed(_) => Some("set_sail"),
            Goal::Upgrade(_) | Goal::Upgrades(_) => Some("buy_upgrade"),
            Goal::NewRun(_) => Some("start_run"),
            Goal::Map(_) | Goal::Full => None,
        }
    }

    fn upgrades(&self) -> &[String] {
        match self {
            Goal::Upgrade(upgrade) => std::slice::from_ref(upgrade),
            Goal::Upgrades(upgrades) => upgrades,
            _ => &[],
        }
    }
}

impl GameData {
    /// Adds `tutorial.toml`. A game without one has no tutorial.
    pub fn with_tutorial(mut self, text: &str) -> Result<GameData, DataError> {
        let tutorial: Tutorial = from_toml(Tutorial::FILE, text)?;
        let mut ids = BTreeSet::new();
        for (index, step) in tutorial.steps.iter().enumerate() {
            let err = |field: &str, problem: &str| {
                let field = format!("steps[{index}].{field}");
                Err(DataError::new(Tutorial::FILE, field, problem))
            };
            if !ids.insert(&step.id) {
                return err("id", "is already used");
            }
            if step.goal.is_none() && step.when.is_none() {
                return err("goal", "is missing, and this isn't a hint");
            }
            for (field, goal) in [("goal", &step.goal), ("when", &step.when)] {
                let Some(goal) = goal else { continue };
                if let Err(problem) = self.check_goal(goal) {
                    return err(field, &problem);
                }
            }
        }
        self.tutorial = tutorial;
        Ok(self)
    }

    fn check_goal(&self, goal: &Goal) -> Result<(), String> {
        let levels = self.economy.core_levels.len();
        let mut upgrades = goal.upgrades().iter();
        if let Some(id) = upgrades.find(|id| !self.upgrades.contains_key(*id)) {
            return Err(format!("there is no upgrade called `{id}`"));
        }
        match goal {
            Goal::Build(goal) if !self.buildings.contains_key(&goal.building) => {
                Err(format!("there is no building called `{}`", goal.building))
            }
            Goal::Upgrades(ids) if ids.is_empty() => Err("names no upgrade".to_owned()),
            Goal::Map(id) if !self.maps.contains_key(id) => {
                Err(format!("there is no map called `{id}`"))
            }
            Goal::CoreLevel(level) if usize::from(*level) > levels => {
                Err("the core doesn't have that level".to_owned())
            }
            _ => Ok(()),
        }
    }
}

impl Tutorial {
    pub const FILE: &'static str = "tutorial.toml";
}

impl Game {
    pub fn tutorial(&self) -> TutorialView {
        TutorialView {
            on: !self.state().meta.tutorial.off,
            step: self.tutorial_step().map(|step| self.step_view(step)),
        }
    }

    /// Those that a goal still needs.
    fn missing<'a>(&'a self, goal: &'a Goal) -> impl Iterator<Item = &'a String> {
        let upgrades = goal.upgrades().iter();
        upgrades.filter(|id| self.upgrade_level(id) == 0)
    }

    /// Whether there aren't enough relics left for any of its upgrades. Then it
    /// waits for the next visit, or nothing would say how to go on.
    fn has_to_wait(&self, goal: &Goal) -> bool {
        let buy = |id: &String| Action::BuyUpgrade {
            upgrade: id.clone(),
        };
        !goal.upgrades().is_empty() && !self.missing(goal).any(|id| self.check(&buy(id)).is_ok())
    }

    /// Hints come first. The shrine has its own steps.
    fn tutorial_step(&self) -> Option<&TutorialStep> {
        let ended = self.state().run.ended;
        let steps = &self.data().tutorial.steps;
        let open = || {
            let done = &self.state().meta.tutorial.done;
            steps.iter().filter(|step| !done.contains(&step.id))
        };
        let hint = open().find(|step| {
            let when = step.when.as_ref();
            !ended && when.is_some_and(|when| self.is_reached(when))
        });
        let next = || {
            open().find(|step| {
                let fits = |goal: &Goal| goal.is_for_the_shrine() == ended;
                let goal = step.goal.as_ref();
                step.when.is_none() && goal.is_some_and(|g| fits(g) && !self.has_to_wait(g))
            })
        };
        hint.or_else(next)
    }

    fn step_view(&self, step: &TutorialStep) -> StepView {
        let lessons = self.data().tutorial.steps.iter();
        let lessons: Vec<_> = lessons.filter(|step| step.when.is_none()).collect();
        let index = lessons.iter().position(|other| other.id == step.id);
        let goal = step.goal.as_ref();
        StepView {
            id: step.id.clone(),
            title: step.title.clone(),
            text: step.text.clone(),
            number: index.map(|index| (index + 1, lessons.len())),
            progress: goal.map(|goal| self.progress(goal)),
            action: goal.and_then(|goal| goal.action(self)),
            what: match goal {
                Some(Goal::Build(goal)) => vec![goal.building.clone()],
                Some(goal) => self.missing(goal).cloned().collect(),
                None => Vec::new(),
            },
            tiles: goal.map(|goal| self.places(goal)).unwrap_or_default(),
        }
    }

    fn is_reached(&self, goal: &Goal) -> bool {
        let (now, needed) = self.progress(goal);
        now >= needed
    }

    fn progress(&self, goal: &Goal) -> (u32, u32) {
        let (meta, run) = (&self.state().meta, &self.state().run);
        let count = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
        let (now, needed) = match goal {
            Goal::Build(BuildGoal {
                building,
                count: needed,
                level,
            }) => {
                let same = run.buildings.values().filter(|b| b.building == *building);
                if *needed == 1 {
                    // Then the level is what there is to follow.
                    let highest = same.map(|b| b.level).max().unwrap_or(0);
                    (highest.into(), (*level).into())
                } else {
                    (count(same.filter(|b| b.level >= *level).count()), *needed)
                }
            }
            Goal::AnyBuilding(level) => {
                let highest = run.buildings.values().map(|b| b.level).max();
                (highest.unwrap_or(0).into(), (*level).into())
            }
            Goal::Land(needed) => {
                let claimed = run.owned.len().saturating_sub(1 + run.given.len());
                (count(claimed), *needed)
            }
            Goal::CoreLevel(level) => (run.core_level.into(), (*level).into()),
            Goal::Ruins(needed) => (count(run.claimed_ruins.len()), *needed),
            Goal::Sailed(needed) => (meta.sailed, *needed),
            Goal::Upgrade(_) | Goal::Upgrades(_) => {
                let all = goal.upgrades().len();
                (count(all - self.missing(goal).count()), count(all))
            }
            Goal::NewRun(needed) => (if run.ended { 0 } else { meta.sailed }, *needed),
            Goal::Map(id) => ((run.map_id == *id).into(), 1),
            Goal::Full => {
                let full = run.stock.minus(&self.cap()) != crate::PerResource::default();
                (full.into(), 1)
            }
        };
        (now.min(needed), needed)
    }

    /// The building to upgrade for a goal, if it is about a higher level.
    fn best_of(&self, goal: &BuildGoal) -> Option<Hex> {
        if goal.level < 2 {
            return None;
        }
        let same = self.state().run.buildings.iter();
        let same = same.filter(|(_, placed)| placed.building == goal.building);
        let best = same.max_by_key(|(_, placed)| placed.level);
        best.map(|(&tile, _)| tile)
    }

    /// Where the action for a goal is possible, apart from its price.
    fn places(&self, goal: &Goal) -> Vec<Hex> {
        let possible = |action: &dyn Fn(Hex) -> Action| -> Vec<Hex> {
            let tiles = self.revealed();
            tiles
                .filter(|&tile| self.price(&action(tile)).is_ok())
                .collect()
        };
        let claim = |tile| Action::Claim { tile };
        match goal {
            Goal::Build(goal) => {
                if let Some(best) = self.best_of(goal) {
                    return vec![best];
                }
                let building = &goal.building;
                let sites = possible(&|tile| Action::Build {
                    tile,
                    building: building.clone(),
                });
                if !sites.is_empty() {
                    return sites;
                }
                // Otherwise, land that would do.
                let fits = |tile| self.fits(self.terrain(tile), building).is_ok();
                let mut land = possible(&claim);
                if self.data().buildings[building].on_water() {
                    // The water itself, land next to some, or else any land.
                    let water = land.iter().copied().filter(|&tile| fits(tile));
                    let water: Vec<Hex> = water.collect();
                    if !water.is_empty() {
                        return water;
                    }
                    let seen: BTreeSet<Hex> = self.revealed().collect();
                    let shore = |tile: &Hex| {
                        let mut near = tile.neighbours().into_iter();
                        near.any(|next| seen.contains(&next) && fits(next))
                    };
                    let found: Vec<Hex> = land.iter().copied().filter(shore).collect();
                    return if found.is_empty() { land } else { found };
                }
                land.retain(|&tile| fits(tile));
                land
            }
            Goal::AnyBuilding(_) => {
                let mut tiles = possible(&|tile| Action::Upgrade { tile });
                tiles.retain(|&tile| tile != Hex::CENTRE);
                tiles
            }
            Goal::Land(_) => {
                let mut land = possible(&claim);
                land.retain(|&tile| !self.is_blocked(tile));
                land
            }
            Goal::CoreLevel(_) => vec![Hex::CENTRE],
            Goal::Ruins(_) => {
                let mut tiles = possible(&|tile| Action::ClaimRuins { tile });
                let land = possible(&claim).into_iter();
                tiles.extend(land.filter(|&tile| self.ruins(tile).is_some()));
                if !tiles.is_empty() {
                    return tiles;
                }
                // Otherwise, land on the way to the nearest ones within reach.
                let reach = self.core().claim_distance;
                let ruins: Vec<Hex> = self
                    .revealed()
                    .filter(|tile| tile.distance(Hex::CENTRE) <= reach)
                    .filter(|&tile| self.ruins(tile).is_some())
                    .collect();
                let mut land = possible(&claim);
                land.retain(|&tile| !self.is_blocked(tile));
                if ruins.is_empty() {
                    // The land that uncovers the most of what is within reach.
                    let seen: BTreeSet<Hex> = self.revealed().collect();
                    let hidden: Vec<Hex> = self
                        .state()
                        .run
                        .map
                        .keys()
                        .copied()
                        .filter(|tile| tile.distance(Hex::CENTRE) <= reach && !seen.contains(tile))
                        .collect();
                    let sight = self.sight();
                    let uncovers = |tile: Hex| {
                        hidden
                            .iter()
                            .filter(|to| tile.distance(**to) <= sight)
                            .count()
                    };
                    let most = land.iter().map(|&tile| uncovers(tile)).max();
                    land.retain(|&tile| Some(uncovers(tile)) == most);
                    return land;
                }
                let left = |tile: Hex| ruins.iter().map(|&to| tile.distance(to)).min();
                let least = land.iter().map(|&tile| left(tile)).min();
                land.retain(|&tile| Some(left(tile)) == least);
                land
            }
            Goal::Sailed(_)
            | Goal::Upgrade(_)
            | Goal::Upgrades(_)
            | Goal::NewRun(_)
            | Goal::Map(_)
            | Goal::Full => Vec::new(),
        }
    }

    /// The steps whose goals have been reached now, but not before.
    pub(crate) fn newly_done(&self) -> Vec<String> {
        let done = &self.state().meta.tutorial.done;
        let steps = self.data().tutorial.steps.iter();
        steps
            .filter(|step| !done.contains(&step.id))
            .filter(|step| step.goal.as_ref().is_some_and(|goal| self.is_reached(goal)))
            .map(|step| step.id.clone())
            .collect()
    }

    /// What is done once the player clicks this step away. For a hint that is
    /// the hint, and for the last step everything but the hints, which still come
    /// after that. Empty for steps that can't be clicked away.
    pub(crate) fn dismissed_with(&self, id: &str) -> Vec<String> {
        let steps = &self.data().tutorial.steps;
        let (hints, lessons): (Vec<_>, Vec<_>) = steps.iter().partition(|s| s.when.is_some());
        if lessons.last().is_some_and(|step| step.id == id) {
            return lessons.iter().map(|step| step.id.clone()).collect();
        }
        let hint = hints.iter().find(|step| step.id == id);
        hint.map(|step| step.id.clone()).into_iter().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::tests::test_data;
    use crate::{Amount, Reason};

    const STEPS: &str = r#"
        [[steps]]
        id = "lumberjack"
        title = "Timber"
        text = "Build one."
        goal = { build = { building = "lumberjack" } }

        [[steps]]
        id = "land"
        title = "Land"
        text = "Claim two."
        goal = { land = 2 }

        [[steps]]
        id = "sail"
        title = "Sail"
        text = "Go."
        goal = { sailed = 1 }

        [[steps]]
        id = "blessing"
        title = "Shrine"
        text = "Buy it."
        goal = { upgrade = "lumber_mill" }

        [[steps]]
        id = "new_run"
        title = "Again"
        text = "Go."
        goal = { new_run = 1 }

        [[steps]]
        id = "full"
        title = "Full"
        text = "Too much."
        when = "full"
    "#;
    const FOREST: Hex = Hex { q: 1, r: -1 };

    fn start() -> Game {
        let data = test_data().with_tutorial(STEPS).unwrap();
        Game::new(data, "first", 1).unwrap()
    }

    fn shown(game: &Game) -> String {
        let step = game.tutorial().step;
        step.map_or("nothing".to_owned(), |step| step.id)
    }

    fn build_lumberjack(game: &mut Game) {
        let (tile, building) = (FOREST, "lumberjack".to_owned());
        game.dispatch(Action::Claim { tile }).unwrap();
        game.dispatch(Action::Build { tile, building }).unwrap();
    }

    #[test]
    fn steps_come_in_order_and_say_where_to_go() {
        let mut game = start();
        let step = game.tutorial().step.unwrap();
        assert_eq!(step.id, "lumberjack");
        assert_eq!(step.number, Some((1, 5)));
        assert_eq!((step.action, step.progress), (Some("build"), Some((0, 1))));
        assert_eq!(step.what, ["lumberjack"]);
        // It has to be claimed first in this data.
        assert!(step.tiles.contains(&FOREST), "{:?}", step.tiles);

        game.advance(300);
        build_lumberjack(&mut game);
        let step = game.tutorial().step.unwrap();
        assert_eq!(step.id, "land");
        // The land under the lumberjack counts.
        assert_eq!(step.progress, Some((1, 2)));
        assert!(!step.tiles.contains(&FOREST));
    }

    #[test]
    fn what_is_already_done_is_skipped_and_stays_done() {
        let mut game = start();
        game.advance(1000);
        game.dispatch(Action::Claim { tile: FOREST }).unwrap();
        let other = Hex { q: 0, r: 1 };
        game.dispatch(Action::Claim { tile: other }).unwrap();
        assert_eq!(shown(&game), "lumberjack");
        let building = "lumberjack".to_owned();
        let tile = FOREST;
        game.dispatch(Action::Build { tile, building }).unwrap();
        assert_eq!(shown(&game), "sail");
        game.dispatch(Action::Destroy { tile }).unwrap();
        assert_eq!(shown(&game), "sail");

        // Being saved includes it.
        let data = test_data().with_tutorial(STEPS).unwrap();
        let loaded = Game::load(data, &game.save()).unwrap();
        assert_eq!(loaded.tutorial(), game.tutorial());
    }

    #[test]
    fn the_shrine_has_its_own_steps() {
        // Even for someone who skipped the others.
        let mut game = start();
        game.state_mut().run.ended = true;
        game.state_mut().meta.sailed = 1;
        game.state_mut().meta.relics = 100;
        assert_eq!(shown(&game), "blessing");
        let upgrade = "lumber_mill".to_owned();
        game.dispatch(Action::BuyUpgrade { upgrade }).unwrap();
        assert_eq!(shown(&game), "new_run");
        // Taking it back doesn't bring its step back.
        game.dispatch(Action::ResetUpgrades).unwrap();
        assert_eq!(shown(&game), "new_run");
        let map = "first".to_owned();
        game.dispatch(Action::StartRun { map }).unwrap();
        assert_eq!(shown(&game), "lumberjack");
    }

    #[test]
    fn several_upgrades_in_any_order_as_far_as_the_relics_go() {
        let steps = STEPS.replace(
            "upgrade = \"lumber_mill\"",
            "upgrades = [\"lumber_mill\", \"smelter\", \"more_stone\"]",
        );
        let data = test_data().with_tutorial(&steps).unwrap();
        let price = |id: &str| data.upgrades[id].costs[0];
        let relics = price("smelter") + price("more_stone");
        let mut game = Game::new(data.clone(), "first", 1).unwrap();
        game.state_mut().run.ended = true;
        game.state_mut().meta.sailed = 1;
        game.state_mut().meta.relics = relics;
        let buy = |upgrade: &str| Action::BuyUpgrade {
            upgrade: upgrade.to_owned(),
        };
        game.dispatch(buy("smelter")).unwrap();
        let step = game.tutorial().step.unwrap();
        assert_eq!(
            (step.id.as_str(), step.progress),
            ("blessing", Some((1, 3)))
        );
        assert_eq!(step.what, ["lumber_mill", "more_stone"]);
        // Without relics the next step says how to go on.
        game.dispatch(buy("more_stone")).unwrap();
        assert_eq!(shown(&game), "new_run");
        // Finishing the last step ends it, also with a step still open.
        let mut finished = game.clone();
        let step = "new_run".to_owned();
        finished.dispatch(Action::DismissHint { step }).unwrap();
        finished.state_mut().meta.relics = price("lumber_mill");
        assert!(finished.tutorial().on && finished.tutorial().step.is_none());
        // Otherwise the next visit goes on where this one stopped.
        game.state_mut().meta.relics = price("lumber_mill");
        assert_eq!(game.tutorial().step.unwrap().what, ["lumber_mill"]);
        game.dispatch(buy("lumber_mill")).unwrap();
        assert_eq!(shown(&game), "new_run");
    }

    #[test]
    fn hints_come_first_and_can_be_clicked_away() {
        let mut game = start();
        game.state_mut().run.stock.timber = Amount::parse("500").unwrap();
        let step = game.tutorial().step.unwrap();
        assert_eq!((step.id.as_str(), step.number), ("full", None));
        let dismiss = |step: &str| Action::DismissHint {
            step: step.to_owned(),
        };
        game.dispatch(dismiss("full")).unwrap();
        assert_eq!(shown(&game), "lumberjack");
        for wrong in ["lumberjack", "nothing"] {
            assert_eq!(game.dispatch(dismiss(wrong)), Err(Reason::UnknownHint));
        }
        // It doesn't come back.
        game.state_mut().run.stock.timber = Amount::ZERO;
        game.state_mut().run.stock.timber = Amount::parse("500").unwrap();
        assert_eq!(shown(&game), "lumberjack");
    }

    #[test]
    fn it_can_be_turned_off_and_on_again() {
        let mut game = start();
        game.advance(300);
        game.dispatch(Action::SetTutorial { on: false }).unwrap();
        assert!(!game.tutorial().on);
        build_lumberjack(&mut game);
        game.dispatch(Action::SetTutorial { on: true }).unwrap();
        assert!(game.tutorial().on);
        assert_eq!(shown(&game), "land");
    }

    #[test]
    fn a_goal_for_a_level_starts_with_the_building_itself() {
        let steps = STEPS.replace("\"lumberjack\" }", "\"lumberjack\", level = 3 }");
        let data = test_data().with_tutorial(&steps).unwrap();
        let mut game = Game::new(data, "first", 1).unwrap();
        game.advance(300);
        let step = game.tutorial().step.unwrap();
        assert_eq!(step.action, Some("build"));
        assert!(step.tiles.contains(&FOREST));
        build_lumberjack(&mut game);
        let step = game.tutorial().step.unwrap();
        assert_eq!((step.action, step.tiles), (Some("upgrade"), vec![FOREST]));
        assert_eq!(step.progress, Some((1, 3)));
    }

    #[test]
    fn replays_and_hashes_ignore_it() {
        let mut game = start();
        game.advance(300);
        build_lumberjack(&mut game);
        let without = Game::load(test_data(), &game.save()).unwrap();
        assert_eq!(without.state_hash(), game.state_hash());
        let replayed = game.replay().play(test_data()).unwrap();
        assert!(game.replay().matches(&replayed));

        // Also right after a run has begun, which finishes a step.
        game.state_mut().run.ended = true;
        game.state_mut().meta.sailed = 1;
        let map = "first".to_owned();
        game.dispatch(Action::StartRun { map }).unwrap();
        let data = test_data().with_tutorial(STEPS).unwrap();
        let replayed = game.replay().play(data).unwrap();
        assert!(game.replay().matches(&replayed));
    }

    #[test]
    fn mistakes_in_the_steps_are_found() {
        for (from, to, field) in [
            (
                "building = \"lumberjack\"",
                "building = \"x\"",
                "steps[0].goal",
            ),
            ("id = \"land\"", "id = \"lumberjack\"", "steps[1].id"),
            (
                "upgrade = \"lumber_mill\"",
                "upgrade = \"x\"",
                "steps[3].goal",
            ),
            ("when = \"full\"", "", "steps[5].goal"),
        ] {
            assert!(STEPS.contains(from));
            let error = test_data().with_tutorial(&STEPS.replacen(from, to, 1));
            assert_eq!(error.unwrap_err().field, field);
        }
    }

    #[cfg(feature = "dev")]
    #[test]
    fn a_cheat_jumps_to_any_step() {
        let mut game = start();
        for step in ["sail", "land", "lumberjack"] {
            let jump = crate::Cheat::JumpInTutorial {
                step: step.to_owned(),
            };
            game.dispatch(Action::Cheat { cheat: jump }).unwrap();
            assert_eq!(shown(&game), step);
        }
    }
}
