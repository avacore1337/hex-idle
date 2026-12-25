//! A player that plans a whole run. It starts from what the simple bot does, and
//! makes thousands of small changes to that list of purchases, keeping those
//! that bring in more relics per hour. The game has no chance in it, so a plan
//! that worked once always works.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;
use std::thread;
use std::time::{Duration, Instant};

use hex_core::{Action, Amount, Cheat, Game, GameData, Hex, PerResource, TICKS_PER_SECOND, Waited};

use crate::Random;
use crate::bots::{self, Boosters, HOUR, MINUTE, Plan, Presence, Sailing, Style, Taste};

const SECOND: u64 = TICKS_PER_SECOND as u64;
/// Nobody clicks faster than this.
const CLICK: u64 = 2 * SECOND;
/// How many purchases after the best moment are kept, because a change may make
/// them worth it.
const TAIL: usize = 25;

/// What the player can do, apart from choosing what to buy.
#[derive(Clone, Copy, Debug)]
pub struct Rules {
    /// Ticks between two looks at the game. 1 for somebody who is always there.
    pub look: u64,
    /// No run takes longer than this.
    pub longest: u64,
    /// No run ends before this.
    pub shortest: u64,
}

impl Rules {
    pub const ALWAYS: Rules = Rules {
        look: 1,
        longest: 24 * HOUR,
        shortest: 0,
    };
}

/// The best moment to set sail with a plan.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Score {
    /// Relics per hour. Tiny if the ship never comes.
    pub rate: f64,
    pub relics: u32,
    pub ticks: u64,
    /// How many purchases it takes until then.
    pub used: usize,
    /// What the search compares: the rate, and a little for a higher income.
    /// Otherwise a player who seldom looks in sees no difference between most
    /// plans, because they all end at the same visit.
    pub worth: f64,
}

/// Told about every purchase.
pub type Watch<'a> = &'a mut (dyn FnMut(&Game, &Action) + 'a);

struct Run<'a, 'w> {
    data: &'a GameData,
    game: Game,
    /// Whether there is a church, so that waiting gives relics.
    prays: bool,
    rules: Rules,
    done: Vec<Action>,
    best: Score,
    /// Told about every purchase.
    watch: Option<Watch<'w>>,
}

enum Outcome {
    Bought,
    Impossible,
    /// There is no time left for it.
    Over,
}

impl Run<'_, '_> {
    fn note(&mut self) {
        let ticks = self.game.tick().max(1);
        if ticks < self.rules.shortest {
            return;
        }
        let relics = self.game.worth();
        let sails = self.game.check(&Action::SetSail).is_ok();
        // Otherwise it is only a hint at what is better.
        let weight = if sails { 1.0 } else { 0.001 };
        let rate = weight * f64::from(relics) * HOUR as f64 / ticks as f64;
        let small = if self.rules.look > MINUTE {
            let (income, _) = self.game.income_and_cap();
            let income: f64 = income.each().iter().map(|(_, i)| bots::units(**i)).sum();
            0.003 * (1.0 + income).ln()
        } else {
            0.0
        };
        let worth = rate * (1.0 + small);
        if worth > self.best.worth {
            self.best = Score {
                worth,
                rate,
                relics,
                ticks,
                used: self.done.len(),
            };
        }
    }

    fn wait(&mut self, ticks: u64) {
        let tick = self.game.tick();
        let end = (tick + ticks).next_multiple_of(self.rules.look);
        let step = u32::try_from(end - tick).unwrap_or(u32::MAX);
        self.game.advance_quickly(step);
    }

    fn buy(&mut self, action: &Action) -> Outcome {
        let pause = if self.rules.look < CLICK && !self.done.is_empty() {
            CLICK
        } else {
            0
        };
        let Rules {
            look,
            longest,
            shortest,
        } = self.rules;
        let mut bought = Ok(Waited::TooLate);
        if self.game.tick() < shortest {
            bought = self.game.buy_when_possible(action, pause, look, shortest);
            if matches!(bought, Ok(Waited::TooLate)) {
                // It could also set sail as soon as it may, before this.
                self.wait(shortest - self.game.tick());
                self.note();
            }
        }
        if matches!(bought, Ok(Waited::TooLate)) {
            bought = self.game.buy_when_possible(action, pause, look, longest);
        }
        if !matches!(bought, Ok(Waited::Bought)) {
            return if self.game.tick() + HOUR > self.rules.longest {
                Outcome::Over
            } else {
                Outcome::Impossible
            };
        }
        self.done.push(action.clone());
        let is = |rule: fn(&hex_core::Building) -> bool, building: &str| {
            rule(&self.data.buildings[building])
        };
        let prays = |b: &hex_core::Building| b.faith_per_second.is_some();
        self.prays =
            self.prays || matches!(action, Action::Build { building, .. } if is(prays, building));
        // Anything else only takes time, and doesn't give relics.
        let counts = match action {
            Action::ClaimRuins { .. } => true,
            Action::Upgrade { tile } => *tile == Hex::CENTRE,
            Action::Build { building, .. } => is(|b| b.harbour, building),
            _ => false,
        };
        if counts || self.prays {
            self.note();
        }
        if let Some(watch) = &mut self.watch {
            watch(&self.game, action);
        }
        Outcome::Bought
    }

    fn destroy(&mut self, action: &Action) -> Outcome {
        if self.game.dispatch_quickly(action).is_err() {
            return Outcome::Impossible;
        }
        self.done.push(action.clone());
        if let Some(watch) = &mut self.watch {
            watch(&self.game, action);
        }
        Outcome::Bought
    }

    /// One line of the plan, with what it needs first.
    fn follow(&mut self, action: &Action) -> Outcome {
        if let Action::Destroy { .. } = action {
            // It is free, so it takes no time.
            return self.destroy(action);
        }
        if let Action::Build { tile, .. } | Action::ClaimRuins { tile } = action
            && !self.game.is_owned(*tile)
        {
            let claimed = self.buy(&Action::Claim { tile: *tile });
            if !matches!(claimed, Outcome::Bought) {
                return claimed;
            }
        }
        if let Action::Build { tile, building } = action
            && let Some((standing, _)) = self.game.building_on(*tile)
        {
            if standing == building {
                return Outcome::Impossible;
            }
            self.destroy(&Action::Destroy { tile: *tile });
        }
        self.buy(action)
    }
}

/// Plays a plan from the start of a run. Returns what it bought, without what
/// turned out to be impossible.
pub fn follow(
    data: &GameData,
    start: &Game,
    plan: &[Action],
    rules: Rules,
    watch: Option<Watch<'_>>,
) -> (Score, Vec<Action>) {
    let mut run = Run {
        data,
        game: start.clone(),
        prays: false,
        rules,
        done: Vec::with_capacity(plan.len() + 8),
        best: Score::default(),
        watch,
    };
    for action in plan {
        if matches!(run.follow(action), Outcome::Over) {
            break;
        }
    }
    let tick = run.game.tick();
    if tick < rules.shortest {
        run.wait(rules.shortest - tick);
        run.note();
    }
    // Faith comes in on its own.
    for _ in 0..12 {
        if !run.prays || run.game.tick() + 10 * MINUTE > rules.longest {
            break;
        }
        run.wait(10 * MINUTE);
        run.note();
    }
    let mut done = run.done;
    done.truncate(run.best.used + TAIL);
    (run.best, done)
}

/// What can stand where, on the part of the map that a run can use.
struct Places {
    /// Each tile, with what fits on it now.
    tiles: Vec<(Hex, Vec<String>)>,
    ruins: Vec<Hex>,
}

impl Places {
    fn new(data: &GameData, start: &Game) -> Places {
        let mut all = start.clone();
        let cheat = Cheat::RevealAll;
        all.dispatch_quickly(&Action::Cheat { cheat })
            .expect("a run has started");
        let fits = all.shrine().fits;
        let farthest = data.economy.core_levels.iter().map(|l| l.claim_distance);
        // Land beyond that can be had too, but hardly anybody builds that far out.
        let farthest = farthest.max().unwrap_or(0);
        let (mut tiles, mut ruins) = (Vec::new(), Vec::new());
        for (tile, info) in all.tiles() {
            if tile == Hex::CENTRE || tile.distance(Hex::CENTRE) > farthest {
                continue;
            }
            let mut terrain = info.terrain.as_str();
            if let Some(found) = &data.terrain[terrain].ruins {
                ruins.push(tile);
                terrain = &found.becomes;
            }
            let fits = fits.get(terrain).into_iter().flatten();
            let fits = fits.filter(|fit| fit.needs.is_none());
            let fits: Vec<String> = fits.map(|fit| fit.building.clone()).collect();
            tiles.push((tile, fits));
        }
        Places { tiles, ruins }
    }

    fn fits(&self, tile: Hex) -> &[String] {
        let found = self.tiles.iter().find(|(other, _)| *other == tile);
        found.map_or(&[], |(_, fits)| fits)
    }
}

fn pick<'a, T>(random: &mut Random, from: &'a [T]) -> Option<&'a T> {
    let count = u32::try_from(from.len()).ok().filter(|count| *count > 0)?;
    from.get(random.below(count) as usize)
}

fn index(random: &mut Random, below: usize) -> usize {
    random.below(u32::try_from(below.max(1)).unwrap_or(u32::MAX)) as usize
}

/// A plan with one to three small changes.
fn change(plan: &[Action], used: usize, places: &Places, random: &mut Random) -> Vec<Action> {
    let mut plan = plan.to_vec();
    for _ in 0..=random.below(3) {
        change_once(&mut plan, used, places, random);
    }
    plan
}

fn change_once(plan: &mut Vec<Action>, used: usize, places: &Places, random: &mut Random) {
    let reach = plan.len().min(used + 5);
    let at = index(random, reach + 1).min(plan.len());
    let standing: Vec<(usize, Hex, String)> = (plan.iter().enumerate())
        .filter_map(|(i, action)| match action {
            Action::Build { tile, building } => Some((i, *tile, building.clone())),
            _ => None,
        })
        .collect();
    let kind = random.below(100);
    match kind {
        // Something earlier or later. Mostly a little.
        0..30 if !plan.is_empty() => {
            let from = at.min(plan.len() - 1);
            let action = plan.remove(from);
            let far = if random.below(3) == 0 { reach + 1 } else { 12 };
            let shift = index(random, far);
            let to = if random.below(2) == 0 {
                from.saturating_sub(shift)
            } else {
                (from + shift).min(plan.len())
            };
            plan.insert(to, action);
        }
        // Something less.
        30..42 if !plan.is_empty() => {
            plan.remove(at.min(plan.len() - 1));
        }
        // One level more, of a building or the core.
        42..62 => {
            if let Some((built, tile, _)) = pick(random, &standing) {
                let to = built + 1 + index(random, plan.len() - built);
                plan.insert(to.min(plan.len()), Action::Upgrade { tile: *tile });
            }
        }
        62..65 => plan.insert(at, Action::Upgrade { tile: Hex::CENTRE }),
        // A new building, next to one that it works with if possible.
        65..80 => {
            let near = pick(random, &standing).map_or(Hex::CENTRE, |(_, tile, _)| *tile);
            let taken: BTreeSet<Hex> = standing.iter().map(|(_, tile, _)| *tile).collect();
            let around: Vec<Hex> = near.neighbours().into_iter().collect();
            let free: Vec<Hex> = (around.into_iter())
                .filter(|tile| !taken.contains(tile) && !places.fits(*tile).is_empty())
                .collect();
            if let Some(&tile) = pick(random, &free)
                && let Some(building) = pick(random, places.fits(tile))
            {
                let building = building.clone();
                plan.insert(at, Action::Build { tile, building });
                for _ in 0..random.below(5) {
                    let later = at + 1 + index(random, plan.len() - at);
                    plan.insert(later.min(plan.len()), Action::Upgrade { tile });
                }
            }
        }
        // Another building in the same place.
        80..88 => {
            if let Some((i, tile, _)) = pick(random, &standing)
                && let Some(building) = pick(random, places.fits(*tile))
            {
                let (tile, building) = (*tile, building.clone());
                plan[*i] = Action::Build { tile, building };
            }
        }
        // Two buildings swap places, with all their levels.
        88..94 => {
            if let (Some((_, a, _)), Some((_, b, _))) =
                (pick(random, &standing), pick(random, &standing))
            {
                swap(plan, *a, *b);
            }
        }
        // A building leaves the plan altogether.
        94..96 => {
            if let Some((_, gone, _)) = pick(random, &standing) {
                plan.retain(|action| {
                    !matches!(action, Action::Build { tile, .. } | Action::Upgrade { tile } if tile == gone)
                });
            }
        }
        // Land, and what lies there.
        96..98 => {
            if let Some((tile, _)) = pick(random, &places.tiles) {
                plan.insert(at, Action::Claim { tile: *tile });
            }
        }
        _ => {
            if let Some(&tile) = pick(random, &places.ruins) {
                plan.insert(at, Action::ClaimRuins { tile });
            }
        }
    }
}

fn swap(plan: &mut [Action], a: Hex, b: Hex) {
    for action in plan {
        if let Action::Build { tile, .. } | Action::Upgrade { tile } = action {
            if *tile == a {
                *tile = b;
            } else if *tile == b {
                *tile = a;
            }
        }
    }
}

/// What the simple bot buys in one run.
pub fn simple_plan(
    data: &GameData,
    start: &Game,
    storage: f64,
    taste: Taste,
    ticks: u64,
) -> Vec<Action> {
    let plan = Plan {
        style: Style::Planner { storage },
        buys_levels: false,
        presence: Presence::Always,
        // It never comes this far, but it builds a harbour for it.
        sailing: Sailing::Every(u64::MAX),
        ticks,
    };
    let log = bots::play_with(data, start.clone(), plan, taste);
    let mut found = Vec::new();
    for event in log.events {
        let Some(tile) = parse(&event.tile) else {
            continue;
        };
        found.push(match event.action {
            "claim" => Action::Claim { tile },
            "build" => Action::Build {
                tile,
                building: event.what,
            },
            "upgrade" => Action::Upgrade { tile },
            "claim_ruins" => Action::ClaimRuins { tile },
            _ => continue,
        });
    }
    found
}

fn parse(tile: &str) -> Option<Hex> {
    let (q, r) = tile.split_once(',')?;
    Some(Hex {
        q: q.parse().ok()?,
        r: r.parse().ok()?,
    })
}

/// How long and how boldly to search.
#[derive(Clone, Copy, Debug)]
pub struct Effort {
    pub time: Duration,
    pub threads: usize,
    /// How much worse a plan may be at first and still be accepted, as a share.
    pub heat: f64,
    pub seed: u64,
}

/// A plan with what it gives.
#[derive(Clone, Debug)]
pub struct Found {
    pub score: Score,
    pub plan: Vec<Action>,
    /// Plans tried.
    pub tried: u64,
}

/// The best plan that it finds, starting from the best of `from`.
///
/// # Panics
///
/// If `from` is empty.
pub fn search(
    data: &GameData,
    start: &Game,
    from: &[Vec<Action>],
    rules: Rules,
    effort: Effort,
) -> Found {
    let places = Places::new(data, start);
    let first = from
        .iter()
        .map(|plan| follow(data, start, plan, rules, None))
        .collect::<Vec<_>>();
    let top = first
        .iter()
        .max_by(|a, b| a.0.worth.total_cmp(&b.0.worth))
        .expect("there is a plan to start from")
        .clone();
    let shared = Mutex::new((top, 0_u64));
    let begin = Instant::now();
    thread::scope(|scope| {
        for thread in 0..effort.threads {
            let (shared, places, first) = (&shared, &places, &first);
            scope.spawn(move || {
                let mut random = Random(effort.seed * 1000 + thread as u64);
                let mut now = first[thread % first.len()].clone();
                let mut best = now.clone();
                let mut tried = 0_u64;
                let mut joined = 0;
                loop {
                    let part = begin.elapsed().as_secs_f64() / effort.time.as_secs_f64();
                    if part >= 1.0 {
                        break;
                    }
                    // Now and then, everyone goes on from the best one so far.
                    // Less often at first, so that they try different things.
                    let round = (part * part * 12.0) as u32;
                    if round > joined {
                        joined = round;
                        let mut shared = shared.lock().expect("no thread panics");
                        if best.0.worth > shared.0.0.worth {
                            shared.0 = best.clone();
                        } else if thread % 2 == 0 || part > 0.7 {
                            best = shared.0.clone();
                        }
                        now = best.clone();
                    }
                    let heat = effort.heat * (1.0 - part).powi(2) + 1e-5;
                    for _ in 0..20 {
                        let plan = change(&now.1, now.0.used, places, &mut random);
                        // Plans that take far longer won't be better.
                        let longest = (2 * now.0.ticks + HOUR).min(rules.longest);
                        let next = follow(data, start, &plan, Rules { longest, ..rules }, None);
                        tried += 1;
                        let worse = (now.0.worth / next.0.worth.max(1e-12)).ln();
                        let chance = f64::from(random.below(1 << 20)) / f64::from(1 << 20);
                        if worse <= 0.0 || chance < (-worse / heat).exp() {
                            now = next;
                            if now.0.worth > best.0.worth {
                                best = now.clone();
                            }
                        }
                    }
                }
                let mut shared = shared.lock().expect("no thread panics");
                shared.1 += tried;
                if best.0.worth > shared.0.0.worth {
                    shared.0 = best;
                }
            });
        }
    });
    let ((score, plan), tried) = shared.into_inner().expect("no thread panics");
    Found { score, plan, tried }
}

/// A run with these upgrades, after setting sail `sailed` times. The first run,
/// at 0, has none.
///
/// # Panics
///
/// If the map or an upgrade doesn't exist.
pub fn start(data: &GameData, map: &str, upgrades: &[(&str, u16)], sailed: u32) -> Game {
    let mut game = Game::new(data.clone(), map, data.maps[map].seed).expect("the map exists");
    if sailed == 0 {
        return game;
    }
    let mut act = |action: Action| {
        game.dispatch_quickly(&action)
            .expect("a cheat is always possible");
    };
    for _ in 1..sailed {
        act(Action::Cheat {
            cheat: Cheat::SetSail,
        });
        act(Action::StartRun {
            map: map.to_owned(),
        });
    }
    for (upgrade, level) in upgrades {
        let upgrade = (*upgrade).to_owned();
        let cheat = Cheat::SetUpgrade {
            upgrade,
            level: *level,
        };
        act(Action::Cheat { cheat });
    }
    // They have seen most of the land by then. The upgrades count from the first tick on.
    act(Action::Cheat {
        cheat: Cheat::RevealAll,
    });
    act(Action::Cheat {
        cheat: Cheat::SetSail,
    });
    act(Action::StartRun {
        map: map.to_owned(),
    });
    act(Action::Cheat {
        cheat: Cheat::SetRelics { relics: 0 },
    });
    game
}

/// Plays the plan again with the same calls that the page makes, and at the same
/// times. Fails if the quick way ever did something that the real game doesn't.
pub fn prove(data: &GameData, start: &Game, found: &Found, rules: Rules) -> Result<Game, String> {
    let plan = &found.plan[..found.score.used.min(found.plan.len())];
    let mut steps: Vec<(u64, Action)> = Vec::new();
    let mut watch = |game: &Game, action: &Action| steps.push((game.tick(), action.clone()));
    follow(data, start, plan, rules, Some(&mut watch));
    let mut game = start.clone();
    for (tick, action) in steps {
        let left = u32::try_from(tick - game.tick()).map_err(|e| e.to_string())?;
        game.advance(left);
        let done = game.dispatch(action.clone());
        done.map_err(|e| format!("{action:?} at {tick}: {e:?}"))?;
    }
    let ticks = found.score.ticks.saturating_sub(game.tick());
    game.advance(u32::try_from(ticks).map_err(|e| e.to_string())?);
    if bots::worth(&game.view()) != found.score.relics || game.tick() != found.score.ticks {
        return Err("the relics or the time differ".to_owned());
    }
    let sailed = game.clone().dispatch(Action::SetSail);
    sailed.map_err(|e| format!("can't sail: {e:?}"))?;
    Ok(game)
}

/// What a plan looks like at the moment it sails.
pub struct Picture {
    pub boosters: Boosters,
    pub buildings: BTreeMap<String, Vec<u16>>,
    pub claims: usize,
    pub core: u16,
    pub ruins: usize,
    pub income: PerResource<Amount>,
    pub times: Vec<(u64, String)>,
}

pub fn picture(data: &GameData, start: &Game, found: &Found, rules: Rules) -> Picture {
    let mut last: Option<Game> = None;
    let mut times = Vec::new();
    let plan = &found.plan[..found.score.used.min(found.plan.len())];
    let mut watch = |game: &Game, action: &Action| {
        let name = match action {
            Action::Claim { tile } => format!("claim {tile}"),
            Action::Build { tile, building } => format!("build {building} {tile}"),
            Action::Upgrade { tile } => match game.building_on(*tile) {
                Some((building, level)) => format!("{building} {tile} to {level}"),
                None => format!("castle to {}", game.view().core.level),
            },
            Action::ClaimRuins { tile } => format!("ruins {tile}"),
            _ => return,
        };
        times.push((game.tick(), name));
        last = Some(game.clone());
    };
    follow(data, start, plan, rules, Some(&mut watch));
    let game = last.unwrap_or_else(|| start.clone());
    let view = game.view();
    let mut buildings: BTreeMap<String, Vec<u16>> = BTreeMap::new();
    for tile in view.tiles.values() {
        if let Some(placed) = &tile.building {
            buildings
                .entry(placed.building.clone())
                .or_default()
                .push(placed.level);
        }
    }
    for levels in buildings.values_mut() {
        levels.sort_unstable_by(|a, b| b.cmp(a));
    }
    Picture {
        boosters: Boosters::of(data, &view.tiles),
        buildings,
        claims: view.tiles.values().filter(|t| t.owned).count(),
        core: view.core.level,
        ruins: view.relics.ruins,
        income: view.income_per_second,
        times,
    }
}
