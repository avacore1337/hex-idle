//! Players that follow simple rules, to measure how fast the game goes.

use std::collections::{BTreeMap, BTreeSet};

use hex_core::{
    Action, Amount, Diff, Effect, Fit, Game, GameData, Hex, PerResource, Reason, TICKS_PER_SECOND,
    TileView,
};

use crate::{Random, possible_actions};

pub const MINUTE: u64 = 60 * TICKS_PER_SECOND as u64;
pub const HOUR: u64 = 60 * MINUTE;
pub const DAY: u64 = 24 * HOUR;

/// How long a careless player looks around before buying something, at most.
const CARELESS_PAUSE: u32 = 60 * TICKS_PER_SECOND as u32;
/// And how long they save for it.
const CARELESS_PATIENCE: u64 = 10 * MINUTE;
/// How long a casual player stays each time.
const VISIT: u64 = 20 * MINUTE;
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

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Presence {
    Always,
    /// Plays the first hour, then looks in three times a day for a while.
    ThreeVisits,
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
    pub from_core: u32,
    pub from_ruins: u32,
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
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Log {
    pub events: Vec<Event>,
    pub samples: Vec<Sample>,
    /// The map of each run.
    pub maps: Vec<String>,
    /// Runs that ended by setting sail. The last run may not be among them.
    pub sailed: Vec<EndedRun>,
    /// Purchases at each visit of a player who isn't always there.
    pub visits: Vec<usize>,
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
    let choices = match plan.style {
        Style::Careless { choices } => choices,
        Style::Planner { .. } => 0,
    };
    let mut bot = Bot {
        data,
        game,
        plan,
        random: Random(choices),
        run: 1,
        before: 0,
        best_rate: 0.0,
        best_core: 1,
        here: true,
        done: false,
        log: Log::default(),
    };
    bot.log.maps.push(bot.game.map_id().to_owned());
    bot.sample();
    match (plan.style, plan.presence) {
        (Style::Careless { .. }, _) => bot.play_carelessly(),
        (Style::Planner { storage }, Presence::Always) => bot.play_until(storage, plan.ticks),
        (Style::Planner { storage }, Presence::ThreeVisits) => bot.look_in(storage),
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

impl Bot<'_> {
    fn now(&self) -> u64 {
        self.before + self.game.tick()
    }

    fn is_over(&self) -> bool {
        self.now() >= self.plan.ticks || self.done || self.log.finished.is_some()
    }

    fn play_until(&mut self, storage: f64, end: u64) {
        while self.now() < end && !self.is_over() {
            match self.goal(storage) {
                Some(action) => {
                    let run = self.run;
                    while self.now() < end && !self.is_over() && self.run == run {
                        if self.buy(&action) {
                            self.wait(CLICK);
                            break;
                        }
                        self.wait(self.ticks_until(&action));
                    }
                }
                None => {
                    self.note_stuck();
                    self.wait(MINUTE);
                }
            }
        }
    }

    fn look_in(&mut self, storage: f64) {
        self.play_until(storage, HOUR.min(self.plan.ticks));
        // Morning, midday and evening. The first hour was in the evening.
        let mut next = HOUR;
        for pause in [11, 5, 8].into_iter().cycle() {
            self.here = false;
            next += pause * HOUR;
            while self.now() < next && !self.is_over() {
                self.wait(next - self.now());
            }
            if self.is_over() {
                return;
            }
            let before = self.log.events.len();
            self.here = true;
            self.play_until(storage, self.now() + VISIT);
            self.log.visits.push(self.log.events.len() - before);
        }
    }

    fn check_in(&mut self, storage: f64, eager_runs: u32) {
        while !self.is_over() {
            self.here = true;
            if self.run <= eager_runs {
                while self.goal(storage).is_some_and(|action| self.buy(&action)) {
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
        let mut placed = tiles.values().filter_map(|info| info.building.as_ref());
        let crosses = placed.any(|placed| is_bridge(&placed.building));
        let bridge = bridge(self.data, &self.game.shrine().fits).is_some();
        let room = water < 1 + usize::from(bridge);
        actions.retain(|action| match action {
            Action::Destroy { .. } | Action::Surrender { .. } => false,
            Action::Claim { tile } => room || !is_water(tile),
            Action::Build { building, .. } => !crosses || !is_bridge(building),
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
        match self.plan.sailing {
            Sailing::Never | Sailing::Until { .. } => false,
            Sailing::Every(length) => tick >= length,
            Sailing::Onwards { length, .. } => {
                let eager = matches!(self.plan.presence, Presence::CheckIns { eager_runs } if self.run <= eager_runs);
                tick >= if eager { HOUR } else { length }
            }
            Sailing::Towards(_) => rate < SLOWING * self.best_rate && !self.core_is_near(),
        }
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
                let fits = fill(&preview.cost, &self.game.view().cap) <= REACH;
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
            from_core: view.relics.from_core,
            from_ruins: view.relics.from_ruins,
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
        self.log.sailed.push(EndedRun { ticks, relics });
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
        self.best_rate = 0.0;
        self.sample();
    }

    /// What leads to the goal, once the core allows it. Otherwise the cheapest
    /// one, or any if the player is careless.
    fn next_upgrade(&mut self) -> Option<String> {
        let shrine = self.game.shrine();
        if let Sailing::Towards(goal) | Sailing::Onwards { goal, .. } = self.plan.sailing
            && let Some(upgrade) = shrine.upgrades.get(goal)
            && upgrade.needs_core_level.is_none()
            && upgrade.level == 0
        {
            // First what it still requires, then the goal itself. Nothing else
            // may use up the relics.
            let missing = upgrade.requires.iter();
            let next = missing
                .filter(|id| shrine.upgrades.get(*id).is_some_and(|u| u.level == 0))
                .min_by_key(|id| shrine.upgrades[*id].cost)
                .map_or(goal, String::as_str);
            let next_one = &shrine.upgrades[next];
            let possible = next_one.affordable && next_one.problem.is_none();
            let saves = !matches!(self.plan.sailing, Sailing::Onwards { saves: false, .. });
            if possible || saves {
                return possible.then(|| next.to_owned());
            }
        }
        let mut options: Vec<(u32, String)> = Vec::new();
        for (id, upgrade) in shrine.upgrades {
            if let (true, None, Some(cost)) = (upgrade.affordable, upgrade.problem, upgrade.cost) {
                options.push((cost, id));
            }
        }
        if let Sailing::Onwards { .. } = self.plan.sailing {
            // Something new to do first, and then a mix.
            let opens = |id: &str| {
                let effect = &self.data.upgrades[id].effect;
                matches!(effect, Effect::Unlock(_) | Effect::Terrain(_))
            };
            let bought = self.log.events.iter().rev();
            let has_new = bought
                .take_while(|event| event.run == self.run && event.action == "buy_upgrade")
                .any(|event| opens(&event.what));
            options.sort_by_key(|(cost, id)| (has_new || !opens(id), *cost, id.clone()));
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

    /// What to buy next, even if that means waiting.
    fn goal(&self, storage: f64) -> Option<Action> {
        if let Some(action) = self.harbour() {
            return Some(action);
        }
        let view = self.game.view();
        let options = Options::new(self.data, &self.game, &view);
        let allowed = |option: &&Choice| option.fill <= REACH;

        let elapsed = self.game.tick() as f64 / TICKS_PER_SECOND as f64;
        let patience = (elapsed * PATIENCE).max(LEAST_PATIENCE);
        let mut prizes: Vec<&Choice> = options.prizes.iter().collect();
        prizes.retain(|prize| prize.seconds <= patience);
        let per_relic = |prize: &Choice| prize.seconds / prize.value;
        prizes.sort_by(|a, b| per_relic(a).total_cmp(&per_relic(b)));
        if let Some(prize) = prizes.iter().copied().find(allowed) {
            return Some(prize.action.clone());
        }

        // A prize that doesn't fit in the store is a reason for more room.
        let storage = if prizes.is_empty() {
            storage
        } else {
            storage * 3.0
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
        best.or_else(room).map(|option| option.action.clone())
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
}

struct Options {
    /// What gives relics.
    prizes: Vec<Choice>,
    growth: Vec<Choice>,
}

impl Options {
    fn new(data: &GameData, game: &Game, view: &Diff) -> Options {
        let mut options = Options {
            prizes: Vec::new(),
            growth: Vec::new(),
        };
        let fits = game.shrine().fits;
        for (&tile, info) in &view.tiles {
            if info.building.is_some() || tile == Hex::CENTRE {
                options.add(game, view, Action::Upgrade { tile }, None);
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
                    options.add(game, view, Action::Build { tile, building }, claim.clone());
                }
            }
        }
        options.add_ruins(data, game, view, &fits);
        options
    }

    /// `first` has to be bought before `action`, and becomes the next step.
    fn add(&mut self, game: &Game, view: &Diff, action: Action, first: Option<Action>) {
        let Some(preview) = game.preview(&action) else {
            return;
        };
        let mut cost = preview.cost;
        let step = match first {
            Some(first) => {
                let Some(price) = view.claim_cost.as_ref() else {
                    return;
                };
                cost = cost.plus(price);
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
        let choice = Choice {
            action: step,
            seconds,
            fill: if comes_in(&cost, view, &before.income_per_second) {
                fill(&cost, &view.cap)
            } else {
                f64::INFINITY
            },
            value: grown(
                &before.income_per_second,
                &after.income_per_second,
                LOWEST_INCOME,
            ),
            room: {
                // Room for gold is worth nothing where there is none.
                let mut cap = after.cap.clone();
                if after.income_per_second.gold == Amount::ZERO {
                    cap.gold = before.cap.gold;
                }
                grown(&before.cap, &cap, 1.0) / 4.0
            },
        };
        if relics > 0.0 {
            self.prizes.push(Choice {
                value: relics,
                ..choice
            });
        } else {
            self.growth.push(choice);
        }
    }

    /// The land on the way to the ruins counts towards their price, and so does
    /// a bridge.
    fn add_ruins(&mut self, data: &GameData, game: &Game, view: &Diff, fits: &Fits) {
        let bridge = bridge(data, fits);
        // Water on the way always gets a bridge.
        let crosses = |tile: &Hex| data.terrain[&view.tiles[tile].terrain].blocked;
        for (&tile, info) in &view.tiles {
            if data.terrain[&info.terrain].ruins.is_none() {
                continue;
            }
            let claim = Action::ClaimRuins { tile };
            let Some(preview) = game.preview(&claim) else {
                continue;
            };
            // The way by land, and a shorter one with a new bridge.
            let by_land = path(data, view, tile, false);
            let over_water = bridge.as_ref().and_then(|_| path(data, view, tile, true));
            let shorter = over_water.filter(|way| by_land.as_ref() != Some(way));
            for path in by_land.into_iter().chain(shorter) {
                let steps = path.iter().flat_map(|&tile| {
                    let claim = (!view.tiles[&tile].owned).then_some(Action::Claim { tile });
                    let building = bridge.clone().filter(|_| crosses(&tile));
                    let build = building.map(|building| Action::Build { tile, building });
                    claim.into_iter().chain(build)
                });
                let steps: Vec<Action> = steps.collect();
                let mut cost = preview.cost.clone();
                let income = &preview.before.income_per_second;
                let mut fullest = fill(&cost, &view.cap);
                for (index, step) in steps.iter().enumerate() {
                    let price = match step {
                        Action::Build { building, .. } => view.build_costs.get(building),
                        _ => view.claim_cost.as_ref(),
                    };
                    let price = price.expect("there is a price for whatever is left to buy");
                    cost = cost.plus(price);
                    // Only the first step has to be paid now.
                    if index == 0 {
                        fullest = fullest.max(fill(price, &view.cap));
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
                });
            }
        }
    }
}

/// What fits on each terrain.
type Fits = BTreeMap<String, Vec<Fit>>;

/// The bridge, if it is unlocked.
fn bridge(data: &GameData, fits: &Fits) -> Option<String> {
    let (id, info) = data.buildings.iter().find(|(_, b)| b.bridge)?;
    let mut fits = fits.get(&info.terrain[0])?.iter();
    fits.any(|fit| fit.building == *id && fit.needs.is_none())
        .then(|| id.clone())
}

/// The land to claim to own `goal`, nearest to yours first. `None` if there is
/// no way, as far as the player can see. With `over_water`, one of them
/// can be river, for a new bridge.
fn path(data: &GameData, view: &Diff, goal: Hex, over_water: bool) -> Option<Vec<Hex>> {
    let can_stand = |info: &TileView| {
        let mut bridges = data.buildings.values().filter(|b| b.bridge);
        // A harbour may be in the way.
        info.building.is_none() && bridges.any(|b| b.terrain.contains(&info.terrain))
    };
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
            if tile.distance(Hex::CENTRE) > view.core.claim_distance {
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
                let open = !water || over_water && !crossed && can_stand(info);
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
    relics.from_core + relics.from_ruins + relics.from_churches + relics.from_faith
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
