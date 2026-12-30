//! Players that follow simple rules, to measure how fast the game goes.

use std::collections::{BTreeMap, BTreeSet};

use hex_core::{
    Action, Amount, Diff, Effect, Fit, Game, GameData, Hex, PerResource, Reason, ScoutsView,
    Shrine, TICKS_PER_SECOND, TileView, Totals, Upgrade, Waited,
};

use crate::{Random, possible_actions};

pub const MINUTE: u64 = 60 * TICKS_PER_SECOND as u64;
pub const HOUR: u64 = 60 * MINUTE;
pub const DAY: u64 = 24 * HOUR;

/// How long a careless player looks around before buying something, at most.
const CARELESS_PAUSE: u32 = 60 * TICKS_PER_SECOND as u32;
/// And how long they save for it.
const CARELESS_PATIENCE: u64 = 10 * MINUTE;
/// The day of a player who isn't always there. Most people find a new game in
/// the evening.
const GETS_UP: u64 = 7 * HOUR;
const GOES_TO_BED: u64 = 23 * HOUR;
const EVENING: u64 = 19 * HOUR;
/// How long before going to bed they look in once more.
const LAST_LOOK: u64 = HOUR / 2;
/// Less growth of an income than this doesn't hold their attention.
const NOTICEABLE: f64 = 0.05;
/// After a visit that made income grow by less than this, the next break is
/// longer.
const WORTH_A_VISIT: f64 = 0.25;
/// Relics come in slowly enough to sail below this share of the best rate.
const SLOWING: f64 = 0.9;
/// Even a quick player needs a moment for each purchase.
const CLICK: u64 = 2 * TICKS_PER_SECOND as u64;
/// A resource without income would make everything that needs it look endless.
const LOWEST_INCOME: f64 = 0.1;
/// Goals above this many times the cap are out of reach, as income fades there.
const REACH: f64 = 1.5;
/// A goal that gives relics may take this share of the run so far.
const PATIENCE: f64 = 0.15;
const LEAST_PATIENCE: f64 = 600.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Style {
    /// Buys what grows the economy fastest, and relics once they are cheap
    /// enough. `storage` is how much it values room next to income.
    Planner { storage: f64 },
    /// Builds the tutorial's warehouse, then picks things at random, and
    /// every other time what gives relics. It saves a while for each.
    Careless { choices: u64 },
}

/// When a player with other things to do is there. They sleep from 23 to 7, and
/// look in once more before that. Everything they go by is on the screen:
/// prices, stock and income. They never know what comes later.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Habits {
    /// Leaves once nothing they bought for this long made a noticeable
    /// difference, and nothing is left that they can pay for.
    pub patience: u64,
    /// Leaves after this long, even if there is more to do.
    pub longest_session: u64,
    /// The first break of each run is this long, and every other one after a
    /// visit that was worth it. If it wasn't, the next one is twice as long as the
    /// last. So breaks get longer as income flattens. They also last until the
    /// next purchase is affordable.
    pub shortest_break: u64,
    /// Comes back after this long whatever happens.
    pub longest_break: u64,
    /// The time of day when the game begins, from 7 to 23.
    pub begins_at: u64,
}

impl Habits {
    /// Plays for as long as there is something to do, and then goes away for an
    /// hour.
    pub const SEMI_IDLE: Habits = Habits {
        patience: 5 * MINUTE,
        longest_session: DAY,
        shortest_break: HOUR,
        longest_break: HOUR,
        begins_at: EVENING,
    };
    /// Has time for the active start of a run, and otherwise spends what came in
    /// and leaves. Breaks of two hours or more leave room for a few sessions a
    /// day, and with 8 hours at most there are always a couple.
    pub const LOOKS_IN: Habits = Habits {
        patience: 5 * MINUTE,
        longest_session: HOUR,
        shortest_break: 2 * HOUR,
        longest_break: 8 * HOUR,
        begins_at: EVENING,
    };
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Presence {
    Always,
    /// Comes and goes.
    Sometimes(Habits),
    /// Looks in once a minute in the first runs, and then every 30 minutes, for
    /// two minutes.
    CheckIns {
        eager_runs: u32,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sailing {
    Never,
    /// Never, and stops for good once the run has both.
    Until {
        core_level: u16,
        relics: u32,
    },
    /// After this long, once it is allowed.
    Every(u64),
    /// Once relics come in more slowly than before, unless the next level of
    /// the core is near. Stops for good once this upgrade is bought.
    Towards(&'static str),
    /// After an hour in the eager runs of `CheckIns`, and after `length` in the
    /// others, once it is allowed. Plays on once the goal is bought, on the map
    /// that it leads to. The first thing it buys unlocks something, and the rest is
    /// what is cheapest.
    Onwards {
        goal: &'static str,
        /// Otherwise it buys the goal only if it can right after a run.
        saves: bool,
        length: u64,
    },
}

/// The numbers behind the planner's choices.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Taste {
    /// A price may be this many times what fits in the store.
    pub reach: f64,
    /// A goal that gives relics may take this share of the run so far.
    pub patience: f64,
    /// Or this many seconds, if that is more.
    pub least_patience: f64,
    /// Most that a good place for boosters is worth, compared to how it looks
    /// now.
    pub foresight: f64,
    /// A new building is judged by what it is worth at the best of these levels,
    /// because the land has to pay off too.
    pub grows_to: u16,
    /// How much more it values room than `storage` says, while saving for
    /// something that gives relics.
    pub room_for_prizes: f64,
    /// Sends scouts to all known ruins, instead of leaving it to them.
    pub gives_orders: bool,
}

impl Taste {
    /// Found by trying thousands of others on four starts, from the first run to
    /// the fifth. Goes well with 0.02 for `storage`. Usually much faster than the
    /// default, but on one start in sixty it never sets sail. So it is only for
    /// giving `search` something to begin with.
    pub const SHARP: Taste = Taste {
        reach: 0.755,
        patience: 0.0136,
        least_patience: 1700.0,
        foresight: 0.03,
        grows_to: 11,
        room_for_prizes: 4.2,
        gives_orders: true,
    };
}

impl Default for Taste {
    fn default() -> Taste {
        Taste {
            reach: REACH,
            patience: PATIENCE,
            least_patience: LEAST_PATIENCE,
            foresight: 0.6,
            grows_to: 8,
            room_for_prizes: 3.0,
            gives_orders: true,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Plan {
    pub style: Style,
    /// Buys as many levels of a building as it can pay for, with one click.
    pub buys_levels: bool,
    pub presence: Presence,
    pub sailing: Sailing,
    /// How long it plays in total, over all runs.
    pub ticks: u64,
}

/// One purchase.
#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    pub run: u32,
    /// Since the start of the run.
    pub tick: u64,
    pub action: &'static str,
    /// Empty between runs.
    pub tile: String,
    /// The building or upgrade.
    pub what: String,
}

/// The state once a minute.
#[derive(Clone, Debug, PartialEq)]
pub struct Sample {
    pub run: u32,
    pub tick: u64,
    /// What setting sail would give now.
    pub relics: u32,
    pub can_sail: bool,
    /// Whether the core is high enough for a harbour. Bots that never sail
    /// don't build one.
    pub harbour_allowed: bool,
    pub from_core: u32,
    pub from_ruins: u32,
    pub from_scouts: u32,
    pub income: PerResource<Amount>,
    pub cap: PerResource<Amount>,
    pub stock: PerResource<Amount>,
    pub tiles: usize,
    pub core_level: u16,
}

#[derive(Clone, Debug, PartialEq)]
pub struct EndedRun {
    pub ticks: u64,
    pub relics: u32,
    pub boosters: Boosters,
}

/// One time that a player who isn't always there was there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Session {
    /// Over all runs, from the start of the first.
    pub from: u64,
    pub until: u64,
    pub purchases: usize,
}

/// How well the buildings that make something are placed, on average.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Boosters {
    /// How many buildings next to each of them boost it.
    pub near: f64,
    /// By how much, in percent.
    pub percent: f64,
}

impl Boosters {
    pub fn of(data: &GameData, tiles: &BTreeMap<Hex, TileView>) -> Boosters {
        let (mut count, mut near, mut percent) = (0, 0, 0);
        for (tile, placed) in tiles {
            let Some(placed) = &placed.building else {
                continue;
            };
            if data.buildings[&placed.building]
                .produces_per_second
                .is_none()
            {
                continue;
            }
            count += 1;
            percent += placed.boost;
            let boosts = |hex: &Hex| {
                let other = tiles.get(hex)?.building.as_ref()?;
                let boost = data.buildings[&other.building].boosts.as_ref()?;
                boost.buildings.contains(&placed.building).then_some(())
            };
            near += tile.neighbours().iter().filter_map(boosts).count();
        }
        let all = f64::from(count.max(1));
        Boosters {
            near: near as f64 / all,
            percent: f64::from(percent) / all,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Log {
    pub events: Vec<Event>,
    pub samples: Vec<Sample>,
    /// The map of each run.
    pub maps: Vec<String>,
    /// Runs that ended by setting sail. The last run may not be among them.
    pub sailed: Vec<EndedRun>,
    /// Empty for a player who is always there.
    pub sessions: Vec<Session>,
    /// When there was nothing left to work towards, as run and tick.
    pub stuck: Option<(u32, u64)>,
    /// What stands at the end of the last run, and on how many tiles.
    pub buildings: BTreeMap<String, usize>,
    pub tiles: usize,
    /// When the upgrade it plays towards was bought, over all runs.
    pub finished: Option<u64>,
}

impl Log {
    /// When the first run was first worth this many relics.
    pub fn time_to(&self, relics: u32) -> Option<u64> {
        let first = self.samples.iter().take_while(|s| s.run == 1);
        first
            .into_iter()
            .find(|s| s.relics >= relics)
            .map(|s| s.tick)
    }

    pub fn collected(&self) -> u32 {
        self.sailed.iter().map(|run| run.relics).sum()
    }

    /// The part of the time that the player was there, from 0 to 1.
    pub fn share_present(&self) -> f64 {
        let Some(last) = self.sessions.last() else {
            return 1.0;
        };
        let there: u64 = self.sessions.iter().map(|s| s.until - s.from).sum();
        there as f64 / last.until.max(1) as f64
    }

    pub fn sessions_per_day(&self) -> Option<f64> {
        let last = self.sessions.last()?;
        Some(self.sessions.len() as f64 * DAY as f64 / last.until.max(1) as f64)
    }

    /// Between two sessions, nights included.
    pub fn breaks(&self) -> Vec<u64> {
        let pairs = self.sessions.windows(2);
        pairs.map(|pair| pair[1].from - pair[0].until).collect()
    }

    /// The tiles claimed first in a run, in order.
    pub fn first_claims(&self, run: u32, count: usize) -> Vec<&str> {
        let claims = self
            .events
            .iter()
            .filter(|e| e.run == run && e.action == "claim");
        claims.take(count).map(|e| e.tile.as_str()).collect()
    }
}

struct Bot<'a> {
    data: &'a GameData,
    game: Game,
    plan: Plan,
    taste: Taste,
    random: Random,
    run: u32,
    /// Ticks in the runs before this one.
    before: u64,
    /// The most relics per tick at any time in this run.
    best_rate: f64,
    /// The highest core level in the runs before.
    best_core: u16,
    /// Whether the player is looking.
    here: bool,
    /// When they last got ahead or came back, over all runs.
    last_active: u64,
    /// Income and relics at that time.
    mark: (PerResource<Amount>, u32),
    /// The length of their last break in this run, and all income added up when
    /// they left for it.
    pause: u64,
    income_then: f64,
    done: bool,
    log: Log,
}

/// Plays map `map` by this plan.
///
/// # Panics
///
/// If the map doesn't exist.
pub fn play(data: &GameData, map: &str, plan: Plan) -> Log {
    let seed = data.maps[map].seed;
    let game = Game::new(data.clone(), map, seed).expect("the map exists");
    play_from(data, game, plan)
}

/// Plays on from the start of a run.
pub fn play_from(data: &GameData, game: Game, plan: Plan) -> Log {
    play_with(data, game, plan, Taste::default())
}

/// What the planner buys in a run until `end`, if it waits for each thing that
/// it chose. A bit worse than how it really plays, and far quicker to find out,
/// so that a search has something to begin with.
pub fn quick_plan(
    data: &GameData,
    start: &Game,
    storage: f64,
    taste: Taste,
    end: u64,
) -> Vec<Action> {
    let plan = Plan {
        style: Style::Planner { storage },
        buys_levels: false,
        presence: Presence::Always,
        // It never comes this far, but it builds a harbour for it.
        sailing: Sailing::Every(u64::MAX),
        ticks: end,
    };
    let mut bot = Bot::new(data, start.clone(), plan, taste);
    let mut bought = Vec::new();
    while bot.game.tick() < end {
        if let Some(Goal { action, .. }) = bot.goal(storage)
            && let Ok(Waited::Bought) = bot.game.buy_when_possible(&action, CLICK, 1, end)
        {
            bought.push(action);
        } else {
            bot.game.advance_quickly(MINUTE as u32);
        }
    }
    bought
}

/// Plays on from the start of a run, with another taste.
pub fn play_with(data: &GameData, game: Game, plan: Plan, taste: Taste) -> Log {
    let mut bot = Bot::new(data, game, plan, taste);
    bot.log.maps.push(bot.game.map_id().to_owned());
    bot.sample();
    match (plan.style, plan.presence) {
        (Style::Careless { .. }, _) => bot.play_carelessly(),
        (Style::Planner { storage }, Presence::Always) => bot.play_until(storage, plan.ticks),
        (Style::Planner { storage }, Presence::Sometimes(habits)) => {
            bot.come_and_go(storage, habits);
        }
        (Style::Planner { storage }, Presence::CheckIns { eager_runs }) => {
            bot.check_in(storage, eager_runs);
        }
    }
    let tiles = bot.game.tiles();
    bot.log.tiles = tiles.values().filter(|t| t.owned).count();
    for building in tiles.into_values().filter_map(|t| t.building) {
        *bot.log.buildings.entry(building.building).or_default() += 1;
    }
    bot.log
}

/// What a bot buys next.
struct Goal {
    action: Action,
    /// Whether it is still saving for something that gives relics.
    is_saving: bool,
}

impl<'a> Bot<'a> {
    fn new(data: &'a GameData, game: Game, plan: Plan, taste: Taste) -> Bot<'a> {
        let choices = match plan.style {
            Style::Careless { choices } => choices,
            Style::Planner { .. } => 0,
        };
        Bot {
            data,
            game,
            plan,
            taste,
            random: Random(choices),
            run: 1,
            before: 0,
            best_rate: 0.0,
            best_core: 1,
            here: true,
            last_active: 0,
            mark: (PerResource::default(), 0),
            pause: 0,
            income_then: 0.0,
            done: false,
            log: Log::default(),
        }
    }

    fn now(&self) -> u64 {
        self.before + self.game.tick()
    }

    fn is_over(&self) -> bool {
        self.now() >= self.plan.ticks || self.done || self.log.finished.is_some()
    }

    /// Whether it is time to do something else.
    fn leaves(&self, end: u64) -> bool {
        let quiet = self.now().saturating_sub(self.last_active);
        let is_quiet =
            matches!(self.plan.presence, Presence::Sometimes(habits) if quiet >= habits.patience);
        self.now() >= end || self.is_over() || is_quiet && !self.is_spending()
    }

    fn play_until(&mut self, storage: f64, end: u64) {
        while !self.leaves(end) {
            match self.goal(storage) {
                Some(Goal { action, is_saving }) => {
                    let run = self.run;
                    while !self.leaves(end) && self.run == run {
                        if self.buy(&action) {
                            self.wait(CLICK);
                            break;
                        }
                        self.wait(self.ticks_until(&action));
                        if is_saving {
                            // By now it may have something to spare.
                            break;
                        }
                    }
                }
                None => {
                    self.note_stuck();
                    self.wait(MINUTE);
                }
            }
        }
    }

    fn come_and_go(&mut self, storage: f64, habits: Habits) {
        while !self.is_over() {
            let from = self.now();
            let before = self.log.events.len();
            self.here = true;
            self.last_active = from;
            self.mark = self.standing();
            let time_of_day = (habits.begins_at + from) % DAY;
            let bedtime = from + GOES_TO_BED.saturating_sub(time_of_day);
            self.play_until(storage, bedtime.min(from + habits.longest_session));
            self.log.sessions.push(Session {
                from,
                until: self.log.finished.unwrap_or(self.now()),
                purchases: self.log.events.len() - before,
            });
            if self.is_over() {
                return;
            }
            self.here = false;
            let left = self.now();
            let mut back = left + self.break_length(storage, habits);
            let last_look = bedtime.saturating_sub(LAST_LOOK);
            if back > last_look {
                // Spends what is there before the night, unless they just did.
                back = last_look;
                if back < left + habits.shortest_break {
                    back = bedtime + DAY - GOES_TO_BED + GETS_UP;
                }
            }
            while self.now() < back && !self.is_over() {
                self.wait(back - self.now());
            }
        }
    }

    /// How long until coming back seems worth it, judged by the screen.
    fn break_length(&mut self, storage: f64, habits: Habits) -> u64 {
        let income = self.game.view().income_per_second;
        let all: f64 = sum(&income.zip(&income, |amount, _| units(amount)));
        let was_worth_it = all >= (1.0 + WORTH_A_VISIT) * self.income_then;
        self.income_then = all;
        self.pause = if was_worth_it {
            habits.shortest_break
        } else {
            (2 * self.pause).clamp(habits.shortest_break, habits.longest_break)
        };
        let next = self.goal(storage).map(|goal| self.game.check(&goal.action));
        let seconds = match next {
            Some(Err(Reason::CannotAfford { missing })) => longest(&missing, &income),
            _ => 0.0,
        };
        let affordable = (seconds * TICKS_PER_SECOND as f64) as u64;
        self.pause.max(affordable).min(habits.longest_break)
    }

    /// Whether a purchase made something noticeably better since the last time.
    fn note_progress(&mut self) {
        if !matches!(self.plan.presence, Presence::Sometimes(_)) {
            return;
        }
        let (income, relics) = self.standing();
        let better = income.zip(&self.mark.0, |now, before| {
            units(now) >= (1.0 + NOTICEABLE) * units(before).max(LOWEST_INCOME)
        });
        if relics > self.mark.1 || better.each().into_iter().any(|(_, better)| *better) {
            self.last_active = self.now();
            self.mark = (income, relics);
        }
    }

    fn standing(&self) -> (PerResource<Amount>, u32) {
        let view = self.game.view();
        let relics = worth(&view);
        (view.income_per_second, relics)
    }

    /// Whether there is still something to spend the stock on.
    fn is_spending(&self) -> bool {
        let Style::Planner { storage } = self.plan.style else {
            return false;
        };
        let next = self.goal(storage);
        next.is_some_and(|goal| self.game.check(&goal.action).is_ok())
    }

    fn check_in(&mut self, storage: f64, eager_runs: u32) {
        while !self.is_over() {
            self.here = true;
            if self.run <= eager_runs {
                while (self.goal(storage)).is_some_and(|goal| self.buy(&goal.action)) {
                    self.wait(CLICK);
                }
                self.wait(MINUTE);
                continue;
            }
            self.play_until(storage, self.now() + 2 * MINUTE);
            self.here = false;
            let next = self.now() + 28 * MINUTE;
            while self.now() < next && !self.is_over() {
                self.wait(next - self.now());
            }
        }
    }

    fn play_carelessly(&mut self) {
        let mut taught = false;
        while !self.is_over() {
            let pause = 1 + self.random.below(CARELESS_PAUSE);
            self.wait(pause.into());
            let mut actions = wishes(&self.game, self.data);
            self.keep_sensible(&mut actions);
            if !taught {
                let is_warehouse = |action: &Action| matches!(action, Action::Build { building, .. } if building == "warehouse");
                actions.retain(is_warehouse);
                taught = !actions.is_empty();
            }
            // Whoever has seen what the core needs takes it as soon as possible.
            let core = Action::Upgrade { tile: Hex::CENTRE };
            if taught && self.buy(&core) {
                continue;
            }
            if self.harbour().is_some_and(|action| self.buy(&action)) {
                continue;
            }
            // Everyone knows that relics come from the core and from ruins.
            let tiles = self.game.tiles();
            let mut prizes = actions.clone();
            prizes.retain(|action| match action {
                Action::ClaimRuins { .. } => true,
                Action::Claim { tile } => self.data.terrain[&tiles[tile].terrain].ruins.is_some(),
                action => *action == core,
            });
            // The tutorial shows them the way to the ruins.
            prizes.extend(self.way_to_ruins(f64::INFINITY));
            if !prizes.is_empty() && self.random.below(2) == 0 {
                actions = prizes;
            }
            let count = u32::try_from(actions.len()).unwrap_or(u32::MAX);
            if count > 0 {
                let action = actions.swap_remove(self.random.below(count) as usize);
                let run = self.run;
                let give_up = self.now() + CARELESS_PATIENCE;
                while self.run == run && self.now() < give_up && !self.is_over() {
                    if self.buy(&action) {
                        break;
                    }
                    self.wait(self.ticks_until(&action));
                }
            }
        }
    }

    /// Even careless players don't give things away, or buy water that they have
    /// no use for: one tile for the harbour, and one for a bridge.
    fn keep_sensible(&self, actions: &mut Vec<Action>) {
        let tiles = self.game.tiles();
        let is_water = |tile: &Hex| self.data.terrain[&tiles[tile].terrain].blocked;
        let is_bridge = |building: &str| self.data.buildings[building].bridge;
        let water = (tiles.iter())
            .filter(|(tile, info)| info.owned && is_water(tile))
            .count();
        let placed = tiles.values().filter_map(|info| info.building.as_ref());
        let placed: BTreeSet<&String> = placed.map(|placed| &placed.building).collect();
        let bridges = bridges(self.data, &self.game.shrine().fits);
        let room = water < 1 + bridges.len();
        actions.retain(|action| match action {
            Action::Destroy { .. } | Action::Surrender { .. } => false,
            Action::Claim { tile } => room || !is_water(tile),
            Action::Build { building, .. } => !placed.contains(building) || !is_bridge(building),
            _ => true,
        });
    }

    /// The harbour, once it is all that is missing to set sail, or else land
    /// next to water for it.
    fn harbour(&self) -> Option<Action> {
        if matches!(self.plan.sailing, Sailing::Never | Sailing::Until { .. })
            || self.game.check(&Action::SetSail) != Err(Reason::NoHarbour)
        {
            return None;
        }
        let possible = |action: &Action| {
            let result = self.game.check(action);
            matches!(result, Ok(_) | Err(Reason::CannotAfford { .. }))
        };
        let (building, info) = self.data.buildings.iter().find(|(_, b)| b.harbour)?;
        let tiles = self.game.tiles();
        let water = |tile: &Hex| {
            tiles
                .get(tile)
                .is_some_and(|t| info.terrain.contains(&t.terrain))
        };
        if self.game.view().core.level < info.core_level {
            return None;
        }
        let mut builds = tiles.keys().map(|&tile| Action::Build {
            tile,
            building: building.clone(),
        });
        let claim = |tile: &Hex| Action::Claim { tile: *tile };
        builds
            .find(possible)
            .or_else(|| tiles.keys().filter(|t| water(t)).map(claim).find(possible))
            .or_else(|| {
                let shore = tiles.keys();
                let mut shore = shore.filter(|tile| tile.neighbours().iter().any(water));
                shore.find_map(|tile| Some(claim(tile)).filter(possible))
            })
    }

    /// Buys it if possible now.
    fn buy(&mut self, action: &Action) -> bool {
        if self.game.dispatch(self.click(action)).is_err() {
            return false;
        }
        self.note_progress();
        let (action, tile, what) = match action {
            Action::Claim { tile } => ("claim", tile.to_string(), String::new()),
            Action::Build { tile, building } => ("build", tile.to_string(), building.clone()),
            Action::Upgrade { tile } => {
                let tiles = self.game.tiles();
                let building = tiles[tile].building.as_ref().map(|b| b.building.clone());
                (
                    "upgrade",
                    tile.to_string(),
                    building.unwrap_or_else(|| "core".to_owned()),
                )
            }
            Action::ClaimRuins { tile } => ("claim_ruins", tile.to_string(), String::new()),
            Action::BuyUpgrade { upgrade } => ("buy_upgrade", String::new(), upgrade.clone()),
            _ => return true,
        };
        self.log.events.push(Event {
            run: self.run,
            tick: self.game.tick(),
            action,
            tile,
            what,
        });
        true
    }

    /// The button for several levels, if that is how they play and it buys more
    /// than one.
    fn click(&self, action: &Action) -> Action {
        if let Action::Upgrade { tile } = *action
            && self.plan.buys_levels
            && let Some(level) = self.game.affordable_level(tile)
            && let Some(placed) = &self.game.tiles()[&tile].building
            && level > placed.level + 1
        {
            return Action::UpgradeTo { tile, level };
        }
        action.clone()
    }

    /// Lets time pass, but stops at the next full minute to take a sample.
    fn wait(&mut self, ticks: u64) {
        let tick = self.game.tick();
        let left = self.plan.ticks.saturating_sub(self.now());
        let step = ticks.min(MINUTE - tick % MINUTE).min(left);
        self.game
            .advance(u32::try_from(step).expect("at most a minute"));
        if self.game.tick().is_multiple_of(MINUTE) && step > 0 {
            if self.here && self.taste.gives_orders {
                // Without scouts or known ruins it isn't possible.
                let _ = self.game.dispatch(Action::OrderRuins);
            }
            let relics = self.sample();
            if self.here && self.wants_to_sail(relics) {
                self.sail(relics);
            }
        }
    }

    fn wants_to_sail(&mut self, relics: u32) -> bool {
        let tick = self.game.tick();
        let rate = f64::from(relics) / tick.max(1) as f64;
        self.best_rate = self.best_rate.max(rate);
        if relics == 0 || self.game.check(&Action::SetSail).is_err() {
            return false;
        }
        let wants = match self.plan.sailing {
            Sailing::Never | Sailing::Until { .. } => false,
            Sailing::Every(length) => tick >= length,
            Sailing::Onwards { length, .. } => {
                let eager = matches!(self.plan.presence, Presence::CheckIns { eager_runs } if self.run <= eager_runs);
                tick >= if eager { HOUR } else { length }
            }
            Sailing::Towards(goal) => {
                // Churches can keep the rate up for days, but nobody wants to see
                // the shrine that rarely.
                self.gets(goal, relics)
                    || tick >= DAY
                    || rate < SLOWING * self.best_rate && !self.core_is_near()
            }
        };
        // Nobody leaves right before a scout comes home, or ruins can be claimed.
        let soon = |scouts: ScoutsView| scouts.home_in_ticks.is_some_and(|t| t <= 10 * MINUTE);
        let ruins = || self.way_to_ruins(self.taste.least_patience);
        // Right after a break there is a lot to spend, and that may bring relics.
        let comes_and_goes = matches!(self.plan.presence, Presence::Sometimes(_));
        if wants && comes_and_goes && self.is_spending() {
            return false;
        }
        wants && ruins().is_none() && !self.game.view().scouts.is_some_and(soon)
    }

    /// Whether the relics of this run are enough to buy the goal, with what
    /// must be spent before it.
    fn gets(&self, goal: &str, relics: u32) -> bool {
        let shrine = self.game.shrine();
        // Added up here, because the shrine may not show the goal yet.
        let paid = |(id, upgrade): (&String, &hex_core::UpgradeView)| -> u32 {
            let levels = self.data.upgrades[id].costs.iter();
            levels.take(upgrade.level.into()).sum()
        };
        let spent: u32 = shrine.upgrades.iter().map(paid).sum();
        let have = self.game.view().relics.owned + relics;
        let mut needed = 0;
        for id in self.steps_to(goal, &shrine) {
            let upgrade = &self.data.upgrades[id];
            needed += upgrade.spend_first.saturating_sub(spent + needed);
            needed += upgrade.costs[0];
        }
        have >= needed
    }

    /// What is missing for a goal, the first one to buy first, and at the end
    /// the goal itself.
    fn steps_to(&self, goal: &str, shrine: &Shrine) -> Vec<&'a str> {
        let has = |id: &str| shrine.upgrades.get(id).is_some_and(|u| u.level > 0);
        let mut steps = Vec::new();
        let mut open = vec![goal.to_owned()];
        while let Some(id) = open.pop() {
            let Some((id, upgrade)) = self.data.upgrades.get_key_value(&id) else {
                continue;
            };
            if !has(id) && !steps.contains(&id.as_str()) {
                steps.push(id.as_str());
                open.extend(upgrade.requires.iter().cloned());
            }
        }
        steps.reverse();
        steps
    }

    /// Whether the next core level fits in the store, is worth the wait, and
    /// takes only a small part of the run so far to save for. For a level never
    /// reached before, a player is willing to wait longer.
    fn core_is_near(&self) -> bool {
        let tile = Hex::CENTRE;
        let level = self.game.view().core.level + 1;
        let share = if level > self.best_core { 0.3 } else { 0.15 };
        self.game
            .preview(&Action::Upgrade { tile })
            .is_some_and(|preview| {
                let seconds = longest(&preview.cost, &preview.before.income_per_second);
                let fits = fill(&preview.cost, &self.game.view().cap) <= self.taste.reach;
                let wait = seconds * TICKS_PER_SECOND as f64;
                let now = self.game.tick() as f64;
                // The preview leaves out what faith gave.
                let faith = self.game.view().relics.from_faith;
                let rate = f64::from(preview.after.relics + faith) / (now + wait);
                fits && wait <= now * share && rate >= SLOWING * self.best_rate
            })
    }

    fn sample(&mut self) -> u32 {
        let view = self.game.view();
        let relics = worth(&view);
        if let Sailing::Until { core_level, relics } = self.plan.sailing {
            self.done = view.core.level >= core_level && worth(&view) >= relics;
        }
        self.log.samples.push(Sample {
            run: self.run,
            tick: view.tick,
            relics,
            can_sail: self.game.check(&Action::SetSail).is_ok(),
            harbour_allowed: {
                let mut harbours = self.data.buildings.values().filter(|b| b.harbour);
                harbours.all(|harbour| view.core.level >= harbour.core_level)
            },
            from_core: view.relics.from_core,
            from_ruins: view.relics.from_ruins,
            from_scouts: view.relics.from_scouts,
            income: view.income_per_second,
            cap: view.cap,
            stock: view.stock,
            tiles: view.tiles.values().filter(|t| t.owned).count(),
            core_level: view.core.level,
        });
        relics
    }

    fn sail(&mut self, relics: u32) {
        let possible = "nothing else happens between runs";
        let ticks = self.game.tick();
        self.best_core = self.best_core.max(self.game.view().core.level);
        self.game.dispatch(Action::SetSail).expect(possible);
        let boosters = Boosters::of(self.data, &self.game.tiles());
        self.log.sailed.push(EndedRun {
            ticks,
            relics,
            boosters,
        });
        self.before += ticks;
        while let Some(upgrade) = self.next_upgrade() {
            let is_goal = matches!(self.plan.sailing, Sailing::Towards(goal) if goal == upgrade);
            let bought = self.buy(&Action::BuyUpgrade { upgrade });
            if is_goal && bought {
                self.log.finished = Some(self.before);
                return;
            }
        }
        let map = self.next_map();
        self.log.maps.push(map.clone());
        self.game
            .dispatch(Action::StartRun { map })
            .expect(possible);
        self.run += 1;
        self.last_active = self.now();
        self.mark = self.standing();
        self.income_then = 0.0;
        self.best_rate = 0.0;
        self.sample();
    }

    /// The goal, once enough was spent on others. Otherwise the cheapest one, or
    /// any if the player is careless.
    fn next_upgrade(&mut self) -> Option<String> {
        let shrine = self.game.shrine();
        if let Sailing::Towards(goal) | Sailing::Onwards { goal, .. } = self.plan.sailing
            // First what it still requires, then the goal itself. Nothing else
            // may use up the relics, once enough was spent on others.
            && let Some(next) = self.steps_to(goal, &shrine).first().copied()
            && let Some(next_one) = shrine.upgrades.get(next)
            && next_one.spend_first.is_none()
        {
            let possible = next_one.affordable && next_one.problem.is_none();
            let saves = !matches!(self.plan.sailing, Sailing::Onwards { saves: false, .. });
            if possible || saves {
                return possible.then(|| next.to_owned());
            }
        }
        // Then what the shrine recommends, and saves for it as well.
        if let (Style::Planner { .. }, Sailing::Towards(_)) = (self.plan.style, self.plan.sailing) {
            let open = |(id, upgrade): &(&String, &Upgrade)| {
                let shown = shrine.upgrades.get(*id);
                upgrade.recommended
                    && shown.is_some_and(|u| u.level == 0 && u.spend_first.is_none())
            };
            let next = self.data.upgrades.iter().filter(open);
            if let Some((id, _)) = next.min_by_key(|(_, upgrade)| upgrade.costs[0])
                && let Some(step) = self.steps_to(id, &shrine).first().copied()
                && let Some(shown) = shrine.upgrades.get(step)
                && shown.spend_first.is_none()
            {
                let possible = shown.affordable && shown.problem.is_none();
                return possible.then(|| step.to_owned());
            }
        }
        let mut options: Vec<(u32, String)> = Vec::new();
        for (id, upgrade) in &shrine.upgrades {
            if let (true, None, Some(cost)) = (upgrade.affordable, &upgrade.problem, upgrade.cost) {
                options.push((cost, id.clone()));
            }
        }
        if let Sailing::Onwards { .. } = self.plan.sailing {
            // Something new to do first, and then a mix.
            let opens = |id: &str| opens(&self.data.upgrades[id].effect);
            let bought = self.log.events.iter().rev();
            let has_new = bought
                .take_while(|event| event.run == self.run && event.action == "buy_upgrade")
                .any(|event| opens(&event.what));
            let recommended = |id: &str| {
                let upgrade = &shrine.upgrades[id];
                upgrade.recommended
            };
            options.sort_by_key(|(cost, id)| {
                (!recommended(id), has_new || !opens(id), *cost, id.clone())
            });
        } else {
            options.sort();
        }
        let index = match self.plan.style {
            Style::Planner { .. } => 0,
            Style::Careless { .. } if options.is_empty() => 0,
            Style::Careless { .. } => {
                self.random.below(u32::try_from(options.len()).ok()?) as usize
            }
        };
        options.into_iter().nth(index).map(|(_, id)| id)
    }

    /// The same again, unless a new one is open.
    fn next_map(&self) -> String {
        let here = self.game.map_id().to_owned();
        if !matches!(self.plan.sailing, Sailing::Onwards { .. }) {
            return here;
        }
        let open = |map: &&String| {
            let map = (*map).clone();
            self.game.check(&Action::StartRun { map }).is_ok()
        };
        let upgrades = self.data.upgrades.values();
        let mut new = upgrades.filter_map(|upgrade| match &upgrade.effect {
            Effect::Map(map) => Some(map),
            _ => None,
        });
        new.rfind(open).cloned().unwrap_or(here)
    }

    fn note_stuck(&mut self) {
        let now = (self.run, self.game.tick());
        self.log.stuck.get_or_insert(now);
    }

    /// At least this long, because income only falls while the stock grows.
    fn ticks_until(&self, action: &Action) -> u64 {
        let Err(Reason::CannotAfford { missing }) = self.game.check(action) else {
            return MINUTE;
        };
        let income = self.game.view().income_per_second;
        let seconds = longest(&missing, &income);
        ((seconds * TICKS_PER_SECOND as f64) as u64).clamp(TICKS_PER_SECOND as u64, MINUTE)
    }

    /// How long it saves for something that gives relics, in seconds.
    fn patience(&self) -> f64 {
        let elapsed = self.game.tick() as f64 / TICKS_PER_SECOND as f64;
        (elapsed * self.taste.patience).max(self.taste.least_patience)
    }

    /// The next step to ruins that are within reach. Nobody who sees them builds
    /// a harbour or leaves before taking them.
    fn ruins(&self) -> Option<Action> {
        self.way_to_ruins(self.patience())
    }

    /// The next step to the ruins that take the least time, in seconds, if that is
    /// at most `patience`.
    fn way_to_ruins(&self, patience: f64) -> Option<Action> {
        let view = self.game.view();
        let fits = self.game.shrine().fits;
        let mut options = Options {
            prizes: Vec::new(),
            growth: Vec::new(),
            before: self.game.totals(),
        };
        options.add_ruins(self.data, &self.game, &view, &fits);
        let near = options.prizes.into_iter();
        near.filter(|prize| prize.fill <= self.taste.reach && prize.seconds <= patience)
            .min_by(|a, b| a.seconds.total_cmp(&b.seconds))
            .map(|prize| prize.action)
    }

    /// What to buy next, even if that means waiting.
    fn goal(&self, storage: f64) -> Option<Goal> {
        let buy = |action| Goal {
            action,
            is_saving: false,
        };
        if let Some(harbour) = self.harbour() {
            return Some(buy(self.ruins().unwrap_or(harbour)));
        }
        let view = self.game.view();
        let options = Options::new(&self.taste, self.data, &self.game, &view);
        let allowed = |option: &&Choice| option.fill <= self.taste.reach;

        let patience = self.patience();
        let mut prizes: Vec<&Choice> = options.prizes.iter().collect();
        prizes.retain(|prize| prize.is_worth_it(patience));
        let per_relic = |prize: &Choice| prize.seconds / prize.value;
        prizes.sort_by(|a, b| per_relic(a).total_cmp(&per_relic(b)));
        if let Some(prize) = prizes.iter().copied().find(allowed) {
            if self.game.check(&prize.action).is_ok() {
                return Some(buy(prize.action.clone()));
            }
            // While it saves, it buys whatever the prize doesn't need.
            let stock = self.game.stock();
            let spare = |option: &&Choice| {
                let all = stock.each().into_iter().zip(option.cost.each());
                let mut all = all.zip(prize.cost.each());
                all.all(|(((_, have), (_, price)), (_, needed))| {
                    *price == Amount::ZERO || price.micros() + needed.micros() <= have.micros()
                })
            };
            let score = |option: &Choice| (option.value + storage * option.room) / option.seconds;
            let growth = options.growth.iter().filter(spare);
            let growth = growth.filter(|option| self.game.check(&option.action).is_ok());
            let best = growth
                .filter(|option| score(option) > 0.0)
                .max_by(|a, b| score(a).total_cmp(&score(b)));
            return Some(Goal {
                action: best.unwrap_or(prize).action.clone(),
                is_saving: true,
            });
        }

        // A prize that doesn't fit in the store is a reason for more room.
        let storage = if prizes.is_empty() {
            storage
        } else {
            storage * self.taste.room_for_prizes
        };
        let score = |option: &Choice| (option.value + storage * option.room) / option.seconds;
        let growth = options.growth.iter().filter(allowed);
        let best = growth
            .filter(|option| score(option) > 0.0)
            .max_by(|a, b| score(a).total_cmp(&score(b)));
        // Without anything else to do, even a player who dislikes them builds one.
        let room = || {
            let options = options.growth.iter().filter(allowed);
            options
                .filter(|option| option.room > 0.0)
                .min_by(|a, b| a.seconds.total_cmp(&b.seconds))
        };
        best.or_else(room).map(|option| buy(option.action.clone()))
    }
}

/// Whether an upgrade is something new to do, and not just more of the same.
pub(crate) fn opens(effect: &Effect) -> bool {
    match effect {
        Effect::Unlock(_) | Effect::Terrain(_) | Effect::Map(_) | Effect::Win(_) => true,
        Effect::Scouts(scouts) => scouts.crew > 0,
        _ => false,
    }
}

/// What can be bought now, or at least fits in the store.
fn wishes(game: &Game, data: &GameData) -> Vec<Action> {
    let cap = game.view().cap;
    let mut found = possible_actions(game, data, true);
    found.retain(|action| {
        game.check(action).is_ok()
            || game
                .preview(action)
                .is_some_and(|preview| fill(&preview.cost, &cap) <= 1.0)
    });
    found
}

struct Choice {
    action: Action,
    /// Of everything that it takes, not only of the action.
    cost: PerResource<Amount>,
    /// The price, in seconds of income for each resource added up.
    seconds: f64,
    /// The highest price compared to the cap for that resource. Infinite if
    /// waiting won't ever pay for it.
    fill: f64,
    /// Relics for a prize. Otherwise how much income grows, where 1 doubles
    /// one resource.
    value: f64,
    /// How much the caps grow, where 1 doubles all of them.
    room: f64,
    is_ruins: bool,
}

impl Choice {
    /// Whether a prize takes at most this many seconds, and for ruins this many
    /// for each relic. Otherwise nobody would ever cross the river, although
    /// that pays best.
    fn is_worth_it(&self, patience: f64) -> bool {
        let times = if self.is_ruins { self.value } else { 1.0 };
        self.seconds <= patience * times.max(1.0)
    }
}

/// What a new building gives and costs, at the level with the most for its price.
/// `value` and `cost` are for level 1.
fn grown_up(
    taste: &Taste,
    data: &GameData,
    game: &Game,
    view: &Diff,
    building: &str,
    value: f64,
    cost: f64,
) -> (f64, f64) {
    let info = &data.buildings[building];
    if value <= 0.0 || info.harbour || info.bridge || info.watchtower.is_some() {
        return (value, cost);
    }
    let times = |level: u16| {
        if info.produces_per_second.is_some() {
            units(data.economy.made_at(Amount::ONE, level))
        } else {
            f64::from(level)
        }
    };
    let income = &view.income_per_second;
    let mut best = (value, cost);
    let mut total = cost;
    for level in 1..taste.grows_to {
        let Some(price) = game.level_cost(building, level) else {
            break;
        };
        total += in_seconds(&price, income);
        let worth = value * times(level + 1);
        if worth / total > best.0 / best.1 {
            best = (worth, total);
        }
    }
    best
}

/// How much better a place is than it looks, because of what can still be built
/// around it. A producer wants to share boosters with others of its type, and a
/// booster wants room for more producers.
fn outlook(
    taste: &Taste,
    data: &GameData,
    view: &Diff,
    fits: &Fits,
    tile: Hex,
    building: &str,
) -> f64 {
    let boosts = |id: &str, target: &str| {
        let boost = data.buildings[id].boosts.as_ref();
        boost.is_some_and(|boost| boost.buildings.iter().any(|b| b == target))
    };
    let fit = |(tile, place): (Hex, &TileView), wanted: &dyn Fn(&str) -> bool| {
        let near = place.owned || tile.distance(Hex::CENTRE) <= view.core.claim_distance;
        let mut fits = fits.get(&place.terrain).into_iter().flatten();
        near && place.building.is_none()
            && fits.any(|fit| fit.needs.is_none() && wanted(&fit.building))
    };
    let around = |tile: Hex| {
        let places = tile.neighbours().into_iter();
        places
            .filter(|t| *t != Hex::CENTRE)
            .filter_map(|t| Some((t, view.tiles.get(&t)?)))
    };
    let share = if data.buildings[building].produces_per_second.is_some() {
        // The best place next to it for a booster, by how many it would serve.
        let serves = |spot: Hex| {
            let same = |info: &TileView| {
                info.building
                    .as_ref()
                    .is_some_and(|b| b.building == building)
            };
            around(spot)
                .filter(|(t, info)| *t != tile && same(info))
                .count()
        };
        let spots = around(tile).filter(|&(at, info)| {
            let standing = info
                .building
                .as_ref()
                .is_some_and(|b| boosts(&b.building, building));
            standing || fit((at, info), &|id| boosts(id, building))
        });
        spots.map(|(spot, _)| 1 + serves(spot)).max().unwrap_or(0)
    } else if data.buildings[building].boosts.is_some() {
        around(tile)
            .filter(|&place| fit(place, &|id| boosts(building, id)))
            .count()
    } else {
        0
    };
    1.0 + taste.foresight * share.min(3) as f64 / 3.0
}

struct Options {
    /// What gives relics.
    prizes: Vec<Choice>,
    growth: Vec<Choice>,
    /// Without any of them.
    before: Totals,
}

impl Options {
    fn new(taste: &Taste, data: &GameData, game: &Game, view: &Diff) -> Options {
        let mut options = Options {
            prizes: Vec::new(),
            growth: Vec::new(),
            before: game.totals(),
        };
        let fits = game.shrine().fits;
        for (&tile, info) in &view.tiles {
            if info.building.is_some() || tile == Hex::CENTRE {
                options.add(
                    taste,
                    data,
                    game,
                    view,
                    &fits,
                    Action::Upgrade { tile },
                    None,
                );
                continue;
            }
            let claim = (!info.owned).then_some(Action::Claim { tile });
            if let Some(claim) = &claim
                && !matches!(game.check(claim), Ok(_) | Err(Reason::CannotAfford { .. }))
            {
                continue;
            }
            for fit in fits.get(&info.terrain).into_iter().flatten() {
                if fit.needs.is_none() {
                    let building = fit.building.clone();
                    options.add(
                        taste,
                        data,
                        game,
                        view,
                        &fits,
                        Action::Build { tile, building },
                        claim.clone().map(|claim| (claim, tile)),
                    );
                }
            }
        }
        options.add_ruins(data, game, view, &fits);
        options
    }

    /// `first`, the claim of a tile, has to be bought before `action`, and
    /// becomes the next step.
    #[allow(clippy::too_many_arguments)]
    fn add(
        &mut self,
        taste: &Taste,
        data: &GameData,
        game: &Game,
        view: &Diff,
        fits: &Fits,
        action: Action,
        first: Option<(Action, Hex)>,
    ) {
        let building = match &action {
            Action::Build { building, tile } => Some((building.clone(), *tile)),
            _ => None,
        };
        let Some(preview) = game.preview_from(self.before.clone(), &action) else {
            return;
        };
        let mut cost = preview.cost;
        let step = match first {
            Some((first, tile)) => {
                let Some(price) = game.claim_cost_of(tile, 0) else {
                    return;
                };
                cost = cost.plus(&price);
                first
            }
            None => action,
        };
        let (before, after) = (&preview.before, &preview.after);
        let grown = |before: &PerResource<Amount>, after: &PerResource<Amount>, least: f64| {
            sum(&before.zip(after, |b, a| (units(a) - units(b)) / units(b).max(least)))
        };
        let relics = f64::from(after.relics.saturating_sub(before.relics));
        let seconds = in_seconds(&cost, &before.income_per_second);
        let value = grown(
            &before.income_per_second,
            &after.income_per_second,
            LOWEST_INCOME,
        );
        let (value, seconds) = match &building {
            Some((building, tile)) => {
                let value = value * outlook(taste, data, view, fits, *tile, building);
                grown_up(taste, data, game, view, building, value, seconds)
            }
            None => (value, seconds),
        };
        let choice = Choice {
            is_ruins: matches!(step, Action::ClaimRuins { .. }),
            action: step,
            seconds,
            fill: if comes_in(&cost, view, &before.income_per_second) {
                fill(&cost, &view.cap)
            } else {
                f64::INFINITY
            },
            value,
            room: {
                // Room for gold is worth nothing where there is none.
                let mut cap = after.cap.clone();
                if after.income_per_second.gold == Amount::ZERO {
                    cap.gold = before.cap.gold;
                }
                grown(&before.cap, &cap, 1.0) / 4.0
            },
            cost,
        };
        if relics > 0.0 {
            self.prizes.push(Choice {
                value: relics,
                room: 0.0,
                action: choice.action.clone(),
                cost: choice.cost.clone(),
                ..choice
            });
        }
        // A core level gives both.
        if relics == 0.0 || choice.value > 0.0 {
            self.growth.push(choice);
        }
    }

    /// The land on the way to the ruins counts towards their price, and so does
    /// a bridge.
    fn add_ruins(&mut self, data: &GameData, game: &Game, view: &Diff, fits: &Fits) {
        let bridges = bridges(data, fits);
        let none = Bridges::new();
        // Water and peaks on the way always get a bridge.
        let crosses = |tile: &Hex| bridges.get(&view.tiles[tile].terrain).cloned();
        for (&tile, info) in &view.tiles {
            if data.terrain[&info.terrain].ruins.is_none() {
                continue;
            }
            let claim = Action::ClaimRuins { tile };
            let Some(preview) = game.preview_from(self.before.clone(), &claim) else {
                continue;
            };
            // The way by land, and a shorter one with a new bridge.
            let by_land = path(data, view, tile, &none);
            let over_water = (!bridges.is_empty()).then(|| path(data, view, tile, &bridges));
            let shorter = over_water
                .flatten()
                .filter(|way| by_land.as_ref() != Some(way));
            for path in by_land.into_iter().chain(shorter) {
                let steps = path.iter().flat_map(|&tile| {
                    let claim = (!view.tiles[&tile].owned).then_some(Action::Claim { tile });
                    let build = crosses(&tile).map(|building| Action::Build { tile, building });
                    claim.into_iter().chain(build)
                });
                let steps: Vec<Action> = steps.collect();
                // Free claims have to be used up first.
                let refused = steps.first().is_some_and(|step| {
                    let check = game.check(step);
                    !matches!(check, Ok(_) | Err(Reason::CannotAfford { .. }))
                });
                if refused {
                    continue;
                }
                let mut cost = preview.cost.clone();
                let income = &preview.before.income_per_second;
                let mut fullest = fill(&cost, &view.cap);
                let mut claims = 0;
                for (index, step) in steps.iter().enumerate() {
                    let price = match step {
                        Action::Build { building, .. } => view.build_costs.get(building).cloned(),
                        Action::Claim { tile } => {
                            claims += 1;
                            game.claim_cost_of(*tile, claims - 1)
                        }
                        _ => None,
                    };
                    let price = price.expect("there is a price for whatever is left to buy");
                    cost = cost.plus(&price);
                    // Only the first step has to be paid now.
                    if index == 0 {
                        fullest = fullest.max(fill(&price, &view.cap));
                    }
                }
                self.prizes.push(Choice {
                    action: steps.into_iter().next().unwrap_or_else(|| claim.clone()),
                    seconds: in_seconds(&cost, income),
                    fill: if comes_in(&cost, view, income) {
                        fullest
                    } else {
                        f64::INFINITY
                    },
                    value: f64::from(preview.after.relics - preview.before.relics),
                    room: 0.0,
                    is_ruins: true,
                    cost,
                });
            }
        }
    }
}

/// What fits on each terrain.
type Fits = BTreeMap<String, Vec<Fit>>;

/// What crosses each kind of terrain.
type Bridges = BTreeMap<String, String>;

/// Those that are unlocked.
fn bridges(data: &GameData, fits: &Fits) -> Bridges {
    let is_bridge = |fit: &&Fit| fit.needs.is_none() && data.buildings[&fit.building].bridge;
    let found = fits.iter().filter_map(|(terrain, fits)| {
        let fit = fits.iter().find(is_bridge)?;
        Some((terrain.clone(), fit.building.clone()))
    });
    found.collect()
}

/// The land to claim to own `goal`, nearest to yours first. `None` if there is
/// no way, as far as the player can see. One of the tiles can be for one of these
/// bridges.
fn path(data: &GameData, view: &Diff, goal: Hex, bridges: &Bridges) -> Option<Vec<Hex>> {
    // A harbour may be in the way.
    let can_stand =
        |info: &TileView| info.building.is_none() && bridges.contains_key(&info.terrain);
    let has_limit = data.economy.distance_growth.is_none();
    let is_bridge = |info: &TileView| {
        let placed = info.building.as_ref();
        placed.is_some_and(|b| data.buildings[&b.building].bridge)
    };
    if view.tiles[&goal].owned {
        return Some(Vec::new());
    }
    // Each place is a tile, and whether the way from there to the goal already
    // uses the bridge.
    let start = (goal, false);
    let mut came_from: BTreeMap<(Hex, bool), (Hex, bool)> = BTreeMap::new();
    let mut seen = BTreeSet::from([start]);
    let mut edge = vec![start];
    while !edge.is_empty() {
        let mut next = Vec::new();
        for place in edge {
            let (tile, crossed) = place;
            if has_limit && tile.distance(Hex::CENTRE) > view.core.claim_distance {
                continue;
            }
            for neighbour in tile.neighbours() {
                let Some(info) = view.tiles.get(&neighbour) else {
                    continue;
                };
                let water = data.terrain[&info.terrain].blocked;
                // Your own water leads nowhere without a bridge.
                if info.owned && !water || is_bridge(info) {
                    let mut path = vec![tile];
                    let mut place = place;
                    while let Some(&step) = came_from.get(&place) {
                        path.push(step.0);
                        place = step;
                    }
                    return Some(path);
                }
                let open = !water || !crossed && can_stand(info);
                let other = (neighbour, crossed || water);
                if open && seen.insert(other) {
                    came_from.insert(other, place);
                    next.push(other);
                }
            }
        }
        edge = next;
    }
    None
}

/// What setting sail would give.
pub fn worth(view: &Diff) -> u32 {
    let relics = &view.relics;
    let found = relics.from_ruins + relics.from_scouts;
    relics.from_core + found + relics.from_churches + relics.from_faith
}

pub(crate) fn units(amount: Amount) -> f64 {
    amount.micros() as f64 / Amount::UNIT as f64
}

fn sum(values: &PerResource<f64>) -> f64 {
    values.each().into_iter().map(|(_, value)| value).sum()
}

fn most(values: &PerResource<f64>) -> f64 {
    let values = values.each().into_iter();
    values.map(|(_, value)| *value).fold(0.0, f64::max)
}

fn in_seconds(cost: &PerResource<Amount>, income: &PerResource<Amount>) -> f64 {
    // Never 0, because everything is divided by it.
    sum(&cost.zip(income, |c, i| units(c) / units(i).max(LOWEST_INCOME))).max(0.001)
}

/// Whether every resource that is still missing has income.
fn comes_in(cost: &PerResource<Amount>, view: &Diff, income: &PerResource<Amount>) -> bool {
    let short = cost.zip(&view.stock, |c, stock| c > stock);
    let hopeless = short.zip(income, |short, income| short && income == Amount::ZERO);
    hopeless.each().into_iter().all(|(_, hopeless)| !hopeless)
}

fn longest(cost: &PerResource<Amount>, income: &PerResource<Amount>) -> f64 {
    let seconds = cost.zip(income, |c, i| units(c) / units(i).max(0.001));
    most(&seconds)
}

fn fill(cost: &PerResource<Amount>, cap: &PerResource<Amount>) -> f64 {
    let filled = cost.zip(cap, |c, cap| units(c) / units(cap).max(1.0));
    most(&filled)
}
