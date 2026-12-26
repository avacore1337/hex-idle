//! Scouts walk through the fog, dig loose relics out of ruins and carry them to
//! your land. What they do next is worked out when they are done with something.
//! In between there are only timers, so any amount of time is quick, and it
//! doesn't matter in how many pieces it passes.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use serde::{Deserialize, Serialize};

use crate::{Game, Hex, Reason};

/// `[scouts]` in `economy.toml`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct ScoutRules {
    /// For walking one tile.
    pub step_ticks: u32,
    /// For the first loose relic of a ruin. The second takes twice as long, the
    /// third three times, and so on.
    pub dig_ticks: u32,
    /// Without orders they fetch from ruins up to this many steps from the core
    /// before they explore, and from all others after that.
    pub range: u32,
    /// How many tiles away from themselves they see.
    pub sight: u32,
    /// How many can wait, for each scout.
    pub orders: u32,
    /// How far a scout with room in its bag goes out of its way for another
    /// ruin. Also how far those that were sent into the fog look for one.
    pub detour: u32,
    /// Ruins count as far away from this many steps from the core on.
    pub far: u32,
}

impl Default for ScoutRules {
    fn default() -> ScoutRules {
        ScoutRules {
            step_ticks: 1200,
            dig_ticks: 6000,
            range: 6,
            sight: 1,
            orders: 3,
            detour: 3,
            far: 7,
        }
    }
}

fn is_zero(number: &u32) -> bool {
    *number == 0
}

/// What upgrades give to scouts. Each one names only what it changes.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Scouting {
    /// How many there are.
    #[serde(skip_serializing_if = "is_zero")]
    pub crew: u32,
    /// In percent.
    #[serde(skip_serializing_if = "is_zero")]
    pub walking: u32,
    /// In percent.
    #[serde(skip_serializing_if = "is_zero")]
    pub digging: u32,
    #[serde(skip_serializing_if = "is_zero")]
    pub sight: u32,
    #[serde(skip_serializing_if = "is_zero")]
    pub range: u32,
    /// How many more relics fit into a bag.
    #[serde(skip_serializing_if = "is_zero")]
    pub bag: u32,
    /// How many ruins the map shows from the start.
    #[serde(skip_serializing_if = "is_zero")]
    pub rumours: u32,
    /// How many steps nearer land counts for its price where one has walked.
    #[serde(skip_serializing_if = "is_zero")]
    pub trails: u32,
    /// Whether they cross peaks.
    #[serde(skip_serializing_if = "is_zero")]
    pub climbing: u32,
    /// More loose relics in ruins that are far away.
    #[serde(skip_serializing_if = "is_zero")]
    pub far_relics: u32,
}

impl Scouting {
    fn each(&mut self) -> [&mut u32; 10] {
        [
            &mut self.crew,
            &mut self.walking,
            &mut self.digging,
            &mut self.sight,
            &mut self.range,
            &mut self.bag,
            &mut self.rumours,
            &mut self.trails,
            &mut self.climbing,
            &mut self.far_relics,
        ]
    }

    pub(crate) fn times(&self, levels: u16) -> Scouting {
        let mut all = self.clone();
        for value in all.each() {
            *value = value.saturating_mul(levels.into());
        }
        all
    }

    pub(crate) fn add(&mut self, more: &Scouting) {
        let mut more = more.clone();
        for (total, more) in self.each().into_iter().zip(more.each()) {
            *total = total.saturating_add(*more);
        }
    }
}

/// Everything about scouts in one run.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Scouts {
    pub(crate) crew: Vec<Scout>,
    /// Those that no scout has taken yet, the next one first.
    pub(crate) orders: Vec<Hex>,
    /// How many loose relics are gone, by ruin.
    pub(crate) dug: BTreeMap<Hex, u32>,
    /// Loose relics that have reached your land.
    pub(crate) home: u32,
    /// Where one has walked.
    pub(crate) walked: BTreeSet<Hex>,
}

impl Scouts {
    pub(crate) fn is_none(&self) -> bool {
        *self == Scouts::default()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Scout {
    /// The last tile it reached.
    pub(crate) at: Hex,
    /// How many relics it carries.
    pub(crate) bag: u32,
    /// The order it is busy with.
    pub(crate) order: Option<Hex>,
    /// It was sent into the fog, and goes on exploring there.
    pub(crate) roams: bool,
    pub(crate) task: Task,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub(crate) enum Task {
    /// Nothing to do.
    Idle,
    Walk {
        why: Why,
        /// The tiles that are left. It is between `at` and the first one.
        path: Vec<Hex>,
        /// The tick when it reaches the first one.
        next: u64,
    },
    Dig {
        until: u64,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Why {
    /// Into the dark.
    Explore,
    /// To ruins with loose relics.
    Fetch,
    /// To a place that the player chose.
    Go,
    /// Home with relics.
    Carry,
}

impl Scout {
    fn new() -> Scout {
        Scout {
            at: Hex::CENTRE,
            bag: 0,
            order: None,
            roams: false,
            task: Task::Idle,
        }
    }

    fn next_event(&self) -> Option<u64> {
        match self.task {
            Task::Idle => None,
            Task::Walk { next, .. } => Some(next),
            Task::Dig { until } => Some(until),
        }
    }

    /// Where it can turn around: the tile that it is about to reach.
    fn base(&self) -> Hex {
        match &self.task {
            Task::Walk { path, .. } => path.first().copied().unwrap_or(self.at),
            _ => self.at,
        }
    }

    fn goal(&self, wanted: Why) -> Option<Hex> {
        match &self.task {
            Task::Walk { why, path, .. } if *why == wanted => path.last().copied(),
            _ => None,
        }
    }

    /// The ruin that it is busy with.
    fn ruin(&self) -> Option<Hex> {
        match self.task {
            Task::Dig { .. } => Some(self.at),
            _ => self.goal(Why::Fetch),
        }
    }

    /// Whether it can take an order now.
    fn is_free(&self) -> bool {
        self.order.is_none() && self.bag == 0 && !matches!(self.task, Task::Dig { .. })
    }
}

/// What the page shows about all scouts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ScoutsView {
    pub crew: Vec<ScoutView>,
    /// Whether they do something without orders.
    pub auto: bool,
    /// Those that wait, the next one first.
    pub orders: Vec<Hex>,
    pub most_orders: u32,
    /// For walking one tile.
    pub step_ticks: u64,
    /// Loose relics that this run has brought home.
    pub home: u32,
    /// Those that would be lost by setting sail now.
    pub in_bags: u32,
    /// Until the last of those is home.
    pub home_in_ticks: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ScoutView {
    pub at: Hex,
    pub doing: Doing,
    /// The tiles that are left to walk.
    pub path: Vec<Hex>,
    /// Until it reaches the first of them, or is done digging.
    pub next_in_ticks: Option<u64>,
    /// Until it is at the end of its way, or is done digging.
    pub done_in_ticks: Option<u64>,
    pub bag: u32,
    pub order: Option<Hex>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Doing {
    Idle,
    Explore,
    Fetch,
    Go,
    Carry,
    Dig,
}

/// What there is for scouts in ruins.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Loose {
    pub left: u32,
    pub all: u32,
}

/// What sending a scout somewhere would take.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Trip {
    /// Until it is there, or home again if it brings something.
    pub ticks: u64,
    /// What it brings the first time.
    pub relics: u32,
}

/// How far everything is from one tile, and the way there.
struct Ways {
    /// In the order in which they are reached.
    tiles: Vec<Hex>,
    /// The tile before each one, and the number of steps.
    from: BTreeMap<Hex, (Hex, u32)>,
}

impl Ways {
    fn steps(&self, tile: Hex) -> Option<u32> {
        self.from.get(&tile).map(|(_, steps)| *steps)
    }

    /// Without the first tile.
    fn path(&self, to: Hex) -> Vec<Hex> {
        let mut path = Vec::new();
        let mut at = to;
        while let Some(&(before, steps)) = self.from.get(&at)
            && steps > 0
        {
            path.push(at);
            at = before;
        }
        path.reverse();
        path
    }
}

impl Game {
    fn scouts(&self) -> &Scouts {
        &self.state().run.scouts
    }

    fn crew_mut(&mut self) -> &mut Vec<Scout> {
        &mut self.scouts_mut().crew
    }

    fn step_ticks(&self) -> u64 {
        let percent = u64::from(self.bonuses().scouts.walking) + 100;
        (u64::from(self.data().economy.scouts.step_ticks) * 100 / percent).max(1)
    }

    /// For the next loose relic of a ruin.
    fn dig_ticks(&self, ruin: Hex) -> u64 {
        let gone = self.scouts().dug.get(&ruin).copied().unwrap_or(0);
        let percent = u64::from(self.bonuses().scouts.digging) + 100;
        let first = u64::from(self.data().economy.scouts.dig_ticks);
        (first * (u64::from(gone) + 1) * 100 / percent).max(1)
    }

    fn room(&self) -> u32 {
        self.bonuses().scouts.bag.saturating_add(1)
    }

    /// What there is or was for scouts on a tile. `None` without scouts, and
    /// where there never was anything.
    pub(crate) fn loose(&self, tile: Hex) -> Option<Loose> {
        let bonuses = &self.bonuses().scouts;
        if bonuses.crew == 0 {
            return None;
        }
        let distance = tile.distance(Hex::CENTRE);
        let mut all = self.ruins_at_start(tile)?.prize(distance).loose;
        if all > 0 && distance >= self.data().economy.scouts.far {
            all = all.saturating_add(bonuses.far_relics);
        }
        let gone = self.scouts().dug.get(&tile).copied().unwrap_or(0);
        let left = all.saturating_sub(gone);
        (all > 0).then_some(Loose { left, all })
    }

    /// Whether scouts still have something to fetch there.
    pub(crate) fn has_loose(&self, tile: Hex) -> bool {
        self.loose(tile).is_some_and(|loose| loose.left > 0)
    }

    fn can_walk(&self, tile: Hex) -> bool {
        let Some(terrain) = self.state().run.map.get(&tile) else {
            return false;
        };
        let terrain = &self.data().terrain[terrain];
        !terrain.blocked
            || terrain.scouts_cross
            || (terrain.scouts_climb && self.bonuses().scouts.climbing > 0)
            || self.has_bridge(tile)
    }

    /// Everywhere that a scout can walk to from here, the nearest first.
    fn ways(&self, from: Hex) -> Ways {
        let mut ways = Ways {
            tiles: vec![from],
            from: BTreeMap::from([(from, (from, 0))]),
        };
        let mut next = VecDeque::from([(from, 0)]);
        while let Some((tile, steps)) = next.pop_front() {
            for near in tile.neighbours() {
                if self.can_walk(near) && !ways.from.contains_key(&near) {
                    ways.from.insert(near, (tile, steps + 1));
                    ways.tiles.push(near);
                    next.push_back((near, steps + 1));
                }
            }
        }
        ways
    }

    /// Land that can't be seen yet. The open sea doesn't count.
    fn dark(&self) -> Vec<Hex> {
        let map = &self.state().run.map;
        let hidden = map.iter().filter(|(tile, terrain)| {
            let terrain = &self.data().terrain[*terrain];
            let is_sea = terrain.blocked && !terrain.scouts_cross && !terrain.scouts_climb;
            !is_sea && !self.is_revealed(**tile)
        });
        hidden.map(|(tile, _)| *tile).collect()
    }

    pub(crate) fn scout_sight(&self) -> u32 {
        let rules = &self.data().economy.scouts;
        rules.sight.saturating_add(self.bonuses().scouts.sight)
    }

    /// Whether a scout or an order is already about these ruins.
    fn is_taken(&self, ruin: Hex, but: usize) -> bool {
        let scouts = self.scouts();
        let mut others = scouts.crew.iter().enumerate().filter(|(i, _)| *i != but);
        scouts.orders.contains(&ruin)
            || others.any(|(_, other)| other.order == Some(ruin) || other.ruin() == Some(ruin))
    }

    /// The nearest known ruins that a scout would go to by itself. `anywhere` is
    /// for when there is nothing left to explore.
    fn nearest_ruins(&self, index: usize, ways: &Ways, anywhere: bool) -> Option<Hex> {
        let scout = &self.scouts().crew[index];
        let rules = &self.data().economy.scouts;
        let range = rules.range.saturating_add(self.bonuses().scouts.range);
        let is_near = |tile: Hex| {
            if anywhere {
                true
            } else if scout.roams || scout.bag > 0 {
                ways.steps(tile).is_some_and(|steps| steps <= rules.detour)
            } else {
                tile.distance(Hex::CENTRE) <= range
            }
        };
        let mut tiles = ways.tiles.iter().copied();
        tiles.find(|&tile| {
            self.has_loose(tile)
                && self.is_revealed(tile)
                && is_near(tile)
                && !self.is_taken(tile, index)
        })
    }

    /// The nearest tile from which a scout sees something new.
    fn nearest_dark(&self, index: usize, ways: &Ways) -> Option<Hex> {
        let others = self.scouts().crew.iter().enumerate();
        let others = others.filter(|(i, _)| *i != index);
        let goals: Vec<Hex> = others
            .filter_map(|(_, other)| other.goal(Why::Explore))
            .collect();
        let sight = self.scout_sight();
        let mut dark = self.dark();
        dark.retain(|tile| goals.iter().all(|goal| goal.distance(*tile) > sight));
        let mut tiles = ways.tiles.iter().copied();
        tiles.find(|at| dark.iter().any(|tile| at.distance(*tile) <= sight))
    }

    fn nearest_land(&self, ways: &Ways) -> Option<Hex> {
        let mut tiles = ways.tiles.iter().copied();
        tiles.find(|tile| self.is_owned_tile(*tile))
    }

    /// Forgets the orders that no scout can get to any more. `ways` are those of
    /// the one at `index`.
    fn drop_lost_orders(&mut self, index: usize, ways: &Ways) {
        let orders = self.scouts().orders.iter().copied();
        let mut lost: Vec<Hex> = orders.filter(|tile| ways.steps(*tile).is_none()).collect();
        for other in 0..self.scouts().crew.len() {
            if lost.is_empty() {
                return;
            }
            if other != index {
                let ways = self.ways(self.scouts().crew[other].base());
                lost.retain(|tile| ways.steps(*tile).is_none());
            }
        }
        let orders = &mut self.scouts_mut().orders;
        orders.retain(|tile| !lost.contains(tile));
    }

    /// What a scout does next, from the tile that it is on or about to reach.
    fn choose(&mut self, index: usize) -> Option<(Why, Vec<Hex>)> {
        let ways = self.ways(self.scouts().crew[index].base());
        self.drop_lost_orders(index, &ways);
        if self.scouts().crew[index].bag > 0 {
            let home = self.nearest_land(&ways)?;
            return Some((Why::Carry, ways.path(home)));
        }
        loop {
            if let Some(tile) = self.scouts().crew[index].order {
                if ways.steps(tile).is_some() {
                    let why = if self.has_loose(tile) {
                        Why::Fetch
                    } else {
                        Why::Go
                    };
                    return Some((why, ways.path(tile)));
                }
                // The way there is gone.
                self.crew_mut()[index].order = None;
            }
            // Another scout may get to the ones that this one can't.
            let mut orders = self.scouts().orders.iter();
            let Some(first) = orders.position(|tile| ways.steps(*tile).is_some()) else {
                break;
            };
            let order = self.scouts_mut().orders.remove(first);
            let scout = &mut self.crew_mut()[index];
            scout.order = Some(order);
            scout.roams = false;
        }
        if self.state().meta.scouts_wait {
            self.crew_mut()[index].roams = false;
            return None;
        }
        if let Some(ruins) = self.nearest_ruins(index, &ways, false) {
            return Some((Why::Fetch, ways.path(ruins)));
        }
        if let Some(dark) = self.nearest_dark(index, &ways) {
            return Some((Why::Explore, ways.path(dark)));
        }
        self.crew_mut()[index].roams = false;
        let ruins = self.nearest_ruins(index, &ways, true)?;
        Some((Why::Fetch, ways.path(ruins)))
    }

    /// Whether scouts do something without orders. Whoever digs or carries
    /// finishes that first.
    pub(crate) fn set_auto_scouts(&mut self, on: bool) -> Vec<Hex> {
        self.meta_mut().scouts_wait = !on;
        let now = self.state().run.tick;
        let mut changed = Vec::new();
        for index in 0..self.scouts().crew.len() {
            if self.scouts().crew[index].is_free() {
                changed.extend(self.send(index, now));
            }
        }
        changed
    }

    /// Lets a scout decide again. Between two tiles it goes on to the next one
    /// first. Returns what it now sees.
    fn send(&mut self, index: usize, now: u64) -> Vec<Hex> {
        let choice = self.choose(index);
        let step = self.step_ticks();
        let scout = &mut self.crew_mut()[index];
        let on_the_way = match &scout.task {
            Task::Walk { path, next, .. } => path.first().map(|tile| (*tile, *next)),
            _ => None,
        };
        let (why, mut path) = match choice {
            Some(choice) => choice,
            None if on_the_way.is_some() => (Why::Explore, Vec::new()),
            None => {
                scout.task = Task::Idle;
                return Vec::new();
            }
        };
        let mut next = now.saturating_add(step);
        if let Some((tile, arrives)) = on_the_way {
            path.insert(0, tile);
            next = arrives;
        }
        if path.is_empty() {
            return self.arrive(index, now, why);
        }
        scout.task = Task::Walk { why, path, next };
        Vec::new()
    }

    /// At the end of its way.
    fn arrive(&mut self, index: usize, now: u64, why: Why) -> Vec<Hex> {
        let at = self.scouts().crew[index].at;
        let sight = self.scout_sight();
        let mut changed = self.reveal_within(at, sight);
        self.crew_mut()[index].task = Task::Idle;
        match why {
            // Something may have changed on the way.
            Why::Fetch if self.has_loose(at) => {
                let until = now.saturating_add(self.dig_ticks(at));
                self.crew_mut()[index].task = Task::Dig { until };
                return changed;
            }
            Why::Fetch | Why::Go => {
                let scout = &mut self.crew_mut()[index];
                if scout.order == Some(at) {
                    scout.order = None;
                    scout.roams = true;
                }
            }
            Why::Explore => {}
            Why::Carry => self.unload(index),
        }
        changed.extend(self.send(index, now));
        changed
    }

    /// Only on your land.
    fn unload(&mut self, index: usize) {
        if self.is_owned_tile(self.scouts().crew[index].at) {
            let bag = std::mem::take(&mut self.crew_mut()[index].bag);
            let home = &mut self.scouts_mut().home;
            *home = home.saturating_add(bag);
        }
    }

    /// What happens when the timer of a scout runs out.
    fn scout_event(&mut self, index: usize, now: u64) -> Vec<Hex> {
        let step = self.step_ticks();
        let sight = self.scout_sight();
        let scout = &mut self.crew_mut()[index];
        match &mut scout.task {
            Task::Idle => Vec::new(),
            Task::Dig { .. } => {
                let at = scout.at;
                scout.bag = scout.bag.saturating_add(1);
                scout.roams = false;
                scout.task = Task::Idle;
                let bag = scout.bag;
                let gone = self.scouts_mut().dug.entry(at).or_default();
                *gone = gone.saturating_add(1);
                let mut changed = vec![at];
                if !self.has_loose(at) {
                    let scout = &mut self.crew_mut()[index];
                    scout.order = scout.order.filter(|order| *order != at);
                }
                if bag < self.room() {
                    let ways = self.ways(at);
                    let waits = self.state().meta.scouts_wait;
                    let ordered = self.scouts().crew[index].order.is_some();
                    let more = if waits && !ordered {
                        None
                    } else if self.has_loose(at) {
                        Some(at)
                    } else {
                        self.nearest_ruins(index, &ways, false)
                    };
                    if let Some(ruin) = more {
                        let path = ways.path(ruin);
                        if path.is_empty() {
                            changed.extend(self.arrive(index, now, Why::Fetch));
                        } else {
                            let next = now.saturating_add(step);
                            let why = Why::Fetch;
                            self.crew_mut()[index].task = Task::Walk { why, path, next };
                        }
                        return changed;
                    }
                }
                changed.extend(self.send(index, now));
                changed
            }
            Task::Walk { why, path, next } => {
                let (why, at) = (*why, path.remove(0));
                *next = next.saturating_add(step);
                let ahead = path.first().copied();
                let goal = path.last().copied();
                scout.at = at;
                self.scouts_mut().walked.insert(at);
                let mut changed = vec![at];
                changed.extend(self.reveal_within(at, sight));
                let Some(ahead) = ahead else {
                    changed.extend(self.arrive(index, now, why));
                    return changed;
                };
                if why == Why::Carry && self.is_owned_tile(at) {
                    self.unload(index);
                }
                let pointless = match why {
                    Why::Carry => self.scouts().crew[index].bag == 0,
                    Why::Fetch => goal.is_some_and(|goal| !self.has_loose(goal)),
                    Why::Explore => goal.is_some_and(|goal| {
                        let dark = self.dark();
                        dark.iter().all(|tile| goal.distance(*tile) > sight)
                    }),
                    Why::Go => false,
                };
                // The way may be gone, too.
                if pointless || !self.can_walk(ahead) {
                    self.crew_mut()[index].task = Task::Idle;
                    changed.extend(self.send(index, now));
                }
                changed
            }
        }
    }

    /// Everything that scouts do until this tick. Returns the tiles that have
    /// changed.
    pub(crate) fn move_scouts(&mut self, until: u64) -> Vec<Hex> {
        let mut changed = Vec::new();
        loop {
            let crew = self.scouts().crew.iter().enumerate();
            let events = crew.filter_map(|(index, scout)| Some((scout.next_event()?, index)));
            let Some((now, index)) = events.min().filter(|(now, _)| *now <= until) else {
                return changed;
            };
            changed.extend(self.scout_event(index, now));
            changed.extend(self.wake_scouts(now));
        }
    }

    /// Whoever waits looks for something to do. Something new may have come up
    /// after everything that scouts or the player do.
    pub(crate) fn wake_scouts(&mut self, now: u64) -> Vec<Hex> {
        if self.state().run.ended {
            return Vec::new();
        }
        let count = usize::try_from(self.bonuses().scouts.crew).unwrap_or(usize::MAX);
        if self.scouts().crew.len() != count {
            self.crew_mut().resize(count, Scout::new());
        }
        let mut changed = Vec::new();
        for index in 0..count {
            if self.scouts().crew[index].task == Task::Idle {
                changed.extend(self.send(index, now));
            }
        }
        changed
    }

    /// Shows ruins from the start of a run, the nearest first.
    pub(crate) fn hear_rumours(&mut self) {
        let count = usize::try_from(self.bonuses().scouts.rumours).unwrap_or(usize::MAX);
        let map = self.state().run.map.keys().copied();
        let mut hidden: Vec<Hex> = map
            .filter(|tile| self.has_loose(*tile) && !self.is_revealed(*tile))
            .collect();
        hidden.sort_by_key(|tile| (tile.distance(Hex::CENTRE), *tile));
        for tile in hidden.into_iter().take(count) {
            self.reveal_within(tile, 0);
        }
    }

    fn most_orders(&self) -> u32 {
        let each = self.data().economy.scouts.orders;
        each.saturating_mul(self.bonuses().scouts.crew)
    }

    /// Why no scout can be sent to a tile.
    pub(crate) fn check_order(&self, tile: Hex) -> Result<(), Reason> {
        let scouts = self.scouts();
        if scouts.crew.is_empty() {
            return Err(Reason::NoScouts);
        }
        if !self.is_revealed(tile) {
            return Err(Reason::Hidden);
        }
        let mut crew = scouts.crew.iter();
        if scouts.orders.contains(&tile) || crew.any(|scout| scout.order == Some(tile)) {
            return Err(Reason::AlreadyOrdered);
        }
        let mut crew = scouts.crew.iter();
        let reaches = |scout: &Scout| self.ways(scout.base()).steps(tile).is_some();
        if !self.can_walk(tile) || !crew.any(reaches) {
            return Err(Reason::NoWay);
        }
        let waiting = u32::try_from(scouts.orders.len()).unwrap_or(u32::MAX);
        let most = self.most_orders();
        if waiting >= most && !scouts.crew.iter().any(Scout::is_free) {
            return Err(Reason::TooManyOrders { most });
        }
        Ok(())
    }

    pub(crate) fn check_cancel(&self, tile: Hex) -> Result<(), Reason> {
        let scouts = self.scouts();
        let mut crew = scouts.crew.iter();
        if scouts.orders.contains(&tile) || crew.any(|scout| scout.order == Some(tile)) {
            Ok(())
        } else {
            Err(Reason::NotOrdered)
        }
    }

    /// Those that `order_all` would add, the nearest to the core first.
    pub(crate) fn ruins_to_order(&self) -> Vec<Hex> {
        let mut found: Vec<Hex> = self.revealed().collect();
        found.retain(|tile| self.has_loose(*tile) && self.check_order(*tile).is_ok());
        found.sort_by_key(|tile| (tile.distance(Hex::CENTRE), *tile));
        found
    }

    /// Sends the nearest scout that is free, or lets the order wait.
    pub(crate) fn order_scout(&mut self, tile: Hex) -> Vec<Hex> {
        let now = self.state().run.tick;
        let crew = self.scouts().crew.iter();
        // One may already be busy there by itself.
        let there = crew
            .clone()
            .position(|scout| scout.order.is_none() && scout.ruin() == Some(tile));
        if let Some(index) = there {
            let scout = &mut self.crew_mut()[index];
            scout.order = Some(tile);
            scout.roams = false;
            return Vec::new();
        }
        let free = crew.enumerate().filter(|(_, scout)| scout.is_free());
        let steps = |scout: &Scout| self.ways(scout.base()).steps(tile);
        let nearest = free.filter_map(|(index, scout)| Some((steps(scout)?, index)));
        let Some((_, index)) = nearest.min() else {
            self.scouts_mut().orders.push(tile);
            return Vec::new();
        };
        let scout = &mut self.crew_mut()[index];
        scout.order = Some(tile);
        scout.roams = false;
        self.send(index, now)
    }

    /// Whoever digs or carries finishes that first.
    pub(crate) fn cancel_order(&mut self, tile: Hex) -> Vec<Hex> {
        let now = self.state().run.tick;
        self.scouts_mut().orders.retain(|order| *order != tile);
        let mut crew = self.scouts().crew.iter();
        let Some(index) = crew.position(|scout| scout.order == Some(tile)) else {
            return Vec::new();
        };
        self.crew_mut()[index].order = None;
        if self.scouts().crew[index].is_free() {
            self.send(index, now)
        } else {
            Vec::new()
        }
    }

    /// What sending the nearest scout to a tile now would take. An estimate,
    /// because it may be busy first. `None` if no scout can go there.
    pub fn trip(&self, tile: Hex) -> Option<Trip> {
        if !self.is_revealed(tile) || !self.can_walk(tile) {
            return None;
        }
        let back = self.ways(tile);
        let crew = &self.scouts().crew;
        let any_free = crew.iter().any(Scout::is_free);
        let crew = crew.iter().filter(|scout| !any_free || scout.is_free());
        let there = crew.filter_map(|scout| back.steps(scout.base())).min()?;
        let relics = self.loose(tile).map_or(0, |loose| loose.left);
        let relics = relics.min(self.room());
        let step = self.step_ticks();
        let mut ticks = u64::from(there) * step;
        if relics > 0 {
            let first = self.dig_ticks(tile);
            let gone = self.scouts().dug.get(&tile).copied().unwrap_or(0);
            let each = first / (u64::from(gone) + 1);
            for number in 0..u64::from(relics) {
                ticks = ticks.saturating_add(first + each * number);
            }
            let home = back.steps(self.nearest_land(&back)?)?;
            ticks = ticks.saturating_add(u64::from(home) * step);
        }
        Some(Trip { ticks, relics })
    }

    /// `None` without scouts.
    pub(crate) fn scouts_view(&self) -> Option<ScoutsView> {
        let scouts = self.scouts();
        if scouts.crew.is_empty() {
            return None;
        }
        let now = self.state().run.tick;
        let step = self.step_ticks();
        // From where it is until it has carried home what is in its bag.
        let until_home = |scout: &Scout| {
            if scout.bag == 0 {
                return None;
            }
            let (left, from) = match &scout.task {
                Task::Idle => return None,
                Task::Dig { until } => (until.saturating_sub(now), scout.at),
                Task::Walk { path, next, why } => {
                    let more = u64::try_from(path.len()).unwrap_or(u64::MAX) - 1;
                    let walk = next.saturating_sub(now).saturating_add(more * step);
                    let end = path.last().copied()?;
                    if *why == Why::Fetch {
                        (walk.saturating_add(self.dig_ticks(end)), end)
                    } else {
                        (walk, end)
                    }
                }
            };
            let ways = self.ways(from);
            let home = ways.steps(self.nearest_land(&ways)?)?;
            Some(left.saturating_add(u64::from(home) * step))
        };
        let view = |scout: &Scout| {
            let (doing, path, next) = match &scout.task {
                Task::Idle => (Doing::Idle, Vec::new(), None),
                Task::Dig { until } => (Doing::Dig, Vec::new(), Some(*until)),
                Task::Walk { why, path, next } => {
                    let doing = match why {
                        Why::Explore => Doing::Explore,
                        Why::Fetch => Doing::Fetch,
                        Why::Go => Doing::Go,
                        Why::Carry => Doing::Carry,
                    };
                    (doing, path.clone(), Some(*next))
                }
            };
            let next_in_ticks = next.map(|next| next.saturating_sub(now));
            let more = u64::try_from(path.len()).unwrap_or(0).saturating_sub(1);
            ScoutView {
                at: scout.at,
                doing,
                next_in_ticks,
                done_in_ticks: next_in_ticks.map(|ticks| ticks.saturating_add(more * step)),
                path,
                bag: scout.bag,
                order: scout.order,
            }
        };
        Some(ScoutsView {
            crew: scouts.crew.iter().map(view).collect(),
            auto: !self.state().meta.scouts_wait,
            orders: scouts.orders.clone(),
            most_orders: self.most_orders(),
            step_ticks: step,
            home: scouts.home,
            in_bags: scouts.crew.iter().map(|scout| scout.bag).sum(),
            home_in_ticks: scouts.crew.iter().filter_map(until_home).max(),
        })
    }

    /// The first problem that makes a save impossible to go on with.
    pub(crate) fn scouts_problem(
        data: &crate::GameData,
        run: &crate::game::Run,
    ) -> Option<&'static str> {
        let scouts = &run.scouts;
        let on_map = |tile: &Hex| run.map.contains_key(tile);
        if scouts.crew.len() > 100 || scouts.orders.len() > 1000 {
            return Some("too many scouts");
        }
        for scout in &scouts.crew {
            let mut order = scout.order.iter();
            if !on_map(&scout.at) || !order.all(on_map) {
                return Some("a scout outside the map");
            }
            if let Task::Walk { path, .. } = &scout.task {
                let mut at = scout.at;
                for &tile in path {
                    if !on_map(&tile) || at.distance(tile) > 1 {
                        return Some("a scout on an impossible way");
                    }
                    at = tile;
                }
                if path.is_empty() {
                    return Some("a scout on an impossible way");
                }
            }
        }
        let has_ruins = |tile: &Hex| {
            let terrain = run.map.get(tile).and_then(|id| data.terrain.get(id));
            terrain.is_some_and(|terrain| terrain.ruins.is_some())
        };
        if !scouts.orders.iter().all(on_map)
            || !scouts.walked.iter().all(on_map)
            || !scouts.dug.keys().all(has_ruins)
        {
            return Some("scouts were outside the map");
        }
        None
    }

    /// Lets time pass only for scouts, until one brings something home or
    /// nobody has anything to do.
    #[cfg(feature = "dev")]
    pub(crate) fn hurry_scouts(&mut self) -> Vec<Hex> {
        let now = self.state().run.tick;
        let home = self.scouts().home;
        let mut then = now;
        let mut changed = Vec::new();
        while self.scouts().home == home {
            let crew = self.scouts().crew.iter();
            let Some(next) = crew.filter_map(Scout::next_event).min() else {
                break;
            };
            then = next;
            changed.extend(self.move_scouts(then));
        }
        for scout in self.crew_mut() {
            match &mut scout.task {
                Task::Idle => {}
                Task::Walk { next: at, .. } | Task::Dig { until: at } => {
                    *at = at.saturating_sub(then.saturating_sub(now));
                }
            }
        }
        changed
    }
}

#[cfg(test)]
mod tests;
