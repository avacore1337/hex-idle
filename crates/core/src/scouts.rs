//! Scouts walk through the fog, dig loose relics out of ruins and carry them to
//! your land. What they do next is worked out when they are done with something.
//! In between there are only timers, so any amount of time is quick, and it
//! doesn't matter in how many pieces it passes.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap};

use serde::{Deserialize, Serialize};

use crate::{Game, Hex, Reason};

/// `[scouts]` in `economy.toml`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct ScoutRules {
    /// For walking one tile, on your land.
    pub step_ticks: u32,
    /// How many percent longer that takes for each step that the tile is away
    /// from your land.
    pub farther: u32,
    /// How many percent longer a tile takes where they have to swim.
    pub swimming: u32,
    /// How many steps around itself a scout looks for the quickest tile to
    /// explore from.
    pub around: u32,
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
            farther: 0,
            swimming: 0,
            around: 4,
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
    /// In percent, on top of `walking` for those that follow an order.
    #[serde(skip_serializing_if = "is_zero")]
    pub ordered: u32,
    /// In percent.
    #[serde(skip_serializing_if = "is_zero")]
    pub digging: u32,
    #[serde(skip_serializing_if = "is_zero")]
    pub sight: u32,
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
    /// Whether they cross the river and shallow water.
    #[serde(skip_serializing_if = "is_zero")]
    pub swimming: u32,
    /// More loose relics in ruins that are far away.
    #[serde(skip_serializing_if = "is_zero")]
    pub far_relics: u32,
}

impl Scouting {
    fn each(&mut self) -> [&mut u32; 11] {
        [
            &mut self.crew,
            &mut self.walking,
            &mut self.ordered,
            &mut self.digging,
            &mut self.sight,
            &mut self.bag,
            &mut self.rumours,
            &mut self.trails,
            &mut self.climbing,
            &mut self.swimming,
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
    /// It follows an order, or brings home what it found on one.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) hurries: bool,
    /// It was moved with something in its bag, and brings that home only after
    /// its order.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) sent: bool,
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
        /// The tick when it left `at`. After turning around, when it would have
        /// left, which may be before the run began.
        #[serde(default)]
        since: i64,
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
            hurries: false,
            sent: false,
            task: Task::Idle,
        }
    }

    fn take_order(&mut self, tile: Hex) {
        self.order = Some(tile);
        self.roams = false;
        self.hurries = true;
    }

    /// Taken back, not carried out. So it brings home what it has at its own
    /// speed. Whether it has to decide again.
    fn lose_order(&mut self) -> bool {
        self.order = None;
        self.hurries = false;
        std::mem::take(&mut self.sent) || self.is_free()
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

    /// Since it left the last tile.
    fn gone(&self, now: u64) -> u64 {
        match self.task {
            Task::Walk { since, .. } => {
                u64::try_from(signed(now).saturating_sub(since)).unwrap_or(0)
            }
            _ => 0,
        }
    }

    /// How long it takes to somewhere, and whether it turns around for that.
    /// `ticks` says how long it takes from a tile.
    fn quickest(&self, now: u64, ticks: impl Fn(Hex) -> Option<u64>) -> Option<(u64, bool)> {
        let left = match self.task {
            Task::Walk { next, .. } => next.saturating_sub(now),
            _ => 0,
        };
        let on = ticks(self.base()).map(|on| (left.saturating_add(on), false));
        // What it carries comes first, unless it was moved.
        if (self.bag > 0 && !self.sent) || !matches!(self.task, Task::Walk { .. }) {
            return on;
        }
        let back = ticks(self.at).map(|back| (self.gone(now).saturating_add(back), true));
        on.into_iter().chain(back).min()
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
    /// Loose relics that this run has brought home.
    pub home: u32,
    /// Those that would be lost by setting sail now.
    pub in_bags: u32,
    /// Until the last of those is home.
    pub home_in_ticks: Option<u64>,
}

/// For walking onto a tile with an order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct StepTime {
    pub ticks: u64,
    pub swims: bool,
    /// For digging out the next loose relic there.
    pub dig_ticks: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ScoutView {
    pub at: Hex,
    /// Whether it swims there, and on the next tile that it goes to.
    pub swims: (bool, bool),
    pub doing: Doing,
    /// The tiles that are left to walk.
    pub path: Vec<Hex>,
    /// Until it reaches the first of them, or is done digging.
    pub next_in_ticks: Option<u64>,
    /// The whole step to the first of them.
    pub step_ticks: Option<u64>,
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
    /// The part of that for digging.
    pub dig_ticks: u64,
    /// What it brings the first time.
    pub relics: u32,
}

/// How far everything is from one tile, and the way there.
struct Ways {
    /// In the order in which they are reached.
    tiles: Vec<Hex>,
    /// The tile before each one, the number of steps, and how long they take.
    from: BTreeMap<Hex, (Hex, u32, u64)>,
}

impl Ways {
    fn steps(&self, tile: Hex) -> Option<u32> {
        self.from.get(&tile).map(|(_, steps, _)| *steps)
    }

    fn ticks(&self, tile: Hex) -> Option<u64> {
        self.from.get(&tile).map(|(_, _, ticks)| *ticks)
    }

    /// Without the first tile.
    fn path(&self, to: Hex) -> Vec<Hex> {
        let mut path = Vec::new();
        let mut at = to;
        while let Some(&(before, steps, _)) = self.from.get(&at)
            && steps > 0
        {
            path.push(at);
            at = before;
        }
        path.reverse();
        path
    }
}

/// A tick, for counting back beyond the first one.
fn signed(tick: u64) -> i64 {
    i64::try_from(tick).unwrap_or(i64::MAX)
}

impl Game {
    fn scouts(&self) -> &Scouts {
        &self.state().run.scouts
    }

    fn crew_mut(&mut self) -> &mut Vec<Scout> {
        &mut self.scouts_mut().crew
    }

    /// For walking onto this tile from the one before. `hurries` is for a scout
    /// with an order.
    fn step_ticks(&self, tile: Hex, hurries: bool) -> u64 {
        let rules = &self.data().economy.scouts;
        let bonuses = &self.bonuses().scouts;
        let land = self.state().run.owned.iter();
        let away = land.map(|own| tile.distance(*own)).min().unwrap_or(0);
        let farther = u64::from(rules.farther) * u64::from(away) + 100;
        let swimming = if self.swims(tile) { rules.swimming } else { 0 };
        let ordered = if hurries { bonuses.ordered } else { 0 };
        let faster = u64::from(bonuses.walking) + u64::from(ordered) + 100;
        let longer = farther * (u64::from(swimming) + 100);
        (u64::from(rules.step_ticks) * longer / (faster * 100)).max(1)
    }

    /// Not over a bridge, and not where the water is yours and shallow. A scout
    /// that lost its bridge can end up in any water, also in the ocean.
    fn swims(&self, tile: Hex) -> bool {
        let terrain = &self.data().terrain[&self.state().run.map[&tile]];
        (terrain.scouts_swim || terrain.water)
            && !self.has_bridge(tile)
            && (terrain.blocked || !self.is_owned_tile(tile))
    }

    fn walk_ticks(&self, path: &[Hex], hurries: bool) -> u64 {
        let steps = path.iter().map(|tile| self.step_ticks(*tile, hurries));
        steps.sum()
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

    /// Whether there is a relic that no other scout is digging out already.
    fn can_dig(&self, index: usize, tile: Hex) -> bool {
        let crew = self.scouts().crew.iter().enumerate();
        let others = crew.filter(|(other, scout)| {
            *other != index && scout.at == tile && matches!(scout.task, Task::Dig { .. })
        });
        let left = self.loose(tile).map_or(0, |loose| loose.left);
        usize::try_from(left).unwrap_or(usize::MAX) > others.count()
    }

    fn can_walk(&self, tile: Hex) -> bool {
        let Some(terrain) = self.state().run.map.get(&tile) else {
            return false;
        };
        let terrain = &self.data().terrain[terrain];
        !(terrain.blocked || terrain.scouts_swim)
            || (terrain.scouts_climb && self.bonuses().scouts.climbing > 0)
            || (terrain.scouts_swim && self.bonuses().scouts.swimming > 0)
            // Bridges can begin in shallow water that you own.
            || (!terrain.blocked && self.is_owned_tile(tile))
            || self.has_bridge(tile)
    }

    /// Everywhere that a scout can walk to from here, by the quickest way. What
    /// takes the least time comes first. A scout that lost its bridge may be in
    /// the water, and from there it only goes home.
    fn ways(&self, from: Hex) -> Ways {
        self.ways_for(from, false)
    }

    /// The same, with the time that it takes with an order or without one.
    fn ways_for(&self, from: Hex, hurries: bool) -> Ways {
        let stands = self.can_walk(from);
        self.ways_over(from, hurries, |tile| stands && self.can_walk(tile))
    }

    /// Only where it doesn't have to swim.
    fn dry_ways(&self, from: Hex) -> Ways {
        self.ways_over(from, false, |tile| self.can_walk(tile) && !self.swims(tile))
    }

    /// To the nearest land of yours, or over anything if there is none.
    fn way_home(&self, from: Hex, ways: &Ways) -> Option<Vec<Hex>> {
        match self.nearest_land(ways) {
            Some(home) => Some(ways.path(home)),
            None => self.way_back(from),
        }
    }

    /// To the core over anything, for a scout that is cut off from it, such as
    /// after losing a bridge.
    fn way_back(&self, from: Hex) -> Option<Vec<Hex>> {
        let map = &self.state().run.map;
        let path = self
            .ways_over(from, false, |tile| map.contains_key(&tile))
            .path(Hex::CENTRE);
        (!path.is_empty()).then_some(path)
    }

    fn ways_over(&self, from: Hex, hurries: bool, open: impl Fn(Hex) -> bool) -> Ways {
        let mut ways = Ways {
            tiles: Vec::new(),
            from: BTreeMap::from([(from, (from, 0, 0))]),
        };
        // Of those that take equally long, the first one found comes first.
        let mut next = BinaryHeap::from([Reverse((0, 0, from))]);
        let mut found: u32 = 0;
        while let Some(Reverse((ticks, _, tile))) = next.pop() {
            ways.tiles.push(tile);
            let steps = ways.from[&tile].1 + 1;
            for near in tile.neighbours() {
                // A step takes equally long from all sides, so nothing that
                // comes later leads there sooner.
                if open(near) && !ways.from.contains_key(&near) {
                    let ticks = ticks + self.step_ticks(near, hurries);
                    found += 1;
                    ways.from.insert(near, (tile, steps, ticks));
                    next.push(Reverse((ticks, found, near)));
                }
            }
        }
        ways
    }

    /// Land that can't be seen yet. Water doesn't count.
    fn dark(&self) -> Vec<Hex> {
        let map = &self.state().run.map;
        let hidden = map.iter().filter(|(tile, terrain)| {
            let terrain = &self.data().terrain[*terrain];
            let is_water = terrain.blocked && !terrain.scouts_climb;
            !is_water && !self.is_revealed(**tile)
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
        let is_near = |tile: Hex| {
            if anywhere {
                true
            } else if scout.roams || scout.bag > 0 {
                ways.steps(tile).is_some_and(|steps| steps <= rules.detour)
            } else {
                tile.distance(Hex::CENTRE) <= rules.range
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

    /// A tile from which a scout sees something new. Of those around it, the one
    /// that is the quickest to walk on, so that it stays near your land as long
    /// as there is something to see. If there are none, the nearest one.
    fn next_view(&self, index: usize, ways: &Ways) -> Option<Hex> {
        let others = self.scouts().crew.iter().enumerate();
        let others = others.filter(|(i, _)| *i != index);
        let goals: Vec<Hex> = others
            .filter_map(|(_, other)| other.goal(Why::Explore))
            .collect();
        let sight = self.scout_sight();
        let mut dark = self.dark();
        dark.retain(|tile| goals.iter().all(|goal| goal.distance(*tile) > sight));
        let around = self.data().economy.scouts.around;
        let is_near = |tile: &Hex| ways.steps(*tile).is_some_and(|steps| steps <= around);
        let tiles = ways.tiles.iter().copied();
        let mut views = tiles.filter(|at| dark.iter().any(|tile| at.distance(*tile) <= sight));
        let first = views.next()?;
        // The nearest one of those that are equally quick, because it comes first.
        let near = std::iter::once(first).chain(views).filter(is_near);
        near.min_by_key(|tile| self.step_ticks(*tile, false))
            .or(Some(first))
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
        let scout = &mut self.crew_mut()[index];
        let reaches = scout.order.is_some_and(|tile| ways.steps(tile).is_some());
        scout.sent &= reaches;
        if scout.bag > 0 && !scout.sent {
            let path = self.way_home(self.scouts().crew[index].base(), &ways)?;
            return Some((Why::Carry, path));
        }
        loop {
            if let Some(tile) = self.scouts().crew[index].order {
                if ways.steps(tile).is_some() {
                    let has_room = self.scouts().crew[index].bag < self.room();
                    let why = if has_room && self.has_loose(tile) {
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
            self.crew_mut()[index].take_order(order);
        }
        self.crew_mut()[index].hurries = false;
        if ways.steps(Hex::CENTRE).is_none() {
            self.crew_mut()[index].roams = false;
            let path = self.way_back(self.scouts().crew[index].base())?;
            return Some((Why::Go, path));
        }
        if self.state().meta.scouts_wait {
            self.crew_mut()[index].roams = false;
            return None;
        }
        // Swimming is slow, so everything on this side comes first. Otherwise a
        // scout that can swim brings home less than one that can't.
        if self.bonuses().scouts.swimming > 0 {
            let dry = self.dry_ways(self.scouts().crew[index].base());
            if let Some(next) = self.choose_among(index, &dry) {
                return Some(next);
            }
        }
        let next = self.choose_among(index, &ways);
        if next.is_none() {
            self.crew_mut()[index].roams = false;
        }
        next
    }

    /// What a scout without orders does with these ways to go: ruins nearby,
    /// then into the dark, and then all other ruins.
    fn choose_among(&mut self, index: usize, ways: &Ways) -> Option<(Why, Vec<Hex>)> {
        if let Some(ruins) = self.nearest_ruins(index, ways, false) {
            return Some((Why::Fetch, ways.path(ruins)));
        }
        if let Some(dark) = self.next_view(index, ways) {
            return Some((Why::Explore, ways.path(dark)));
        }
        let ruins = self.nearest_ruins(index, ways, true)?;
        self.crew_mut()[index].roams = false;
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

    /// Between two tiles, a scout goes back to the last one if that is the
    /// quicker way to where it is sent.
    fn turn_around(&mut self, index: usize, to: Hex) {
        let now = self.state().run.tick;
        let scout = &self.scouts().crew[index];
        let way = scout.quickest(now, |from| self.ways_for(from, true).ticks(to));
        if !way.is_some_and(|(_, turns)| turns) {
            return;
        }
        let gone = scout.gone(now);
        let scout = &mut self.crew_mut()[index];
        // As if it came from the other tile, and were just as far along.
        if let Task::Walk {
            why,
            path,
            since,
            next,
        } = &mut scout.task
        {
            let ahead = path[0];
            *why = Why::Go;
            *path = vec![scout.at];
            *since = signed(now).saturating_sub(signed(next.saturating_sub(now)));
            *next = now.saturating_add(gone);
            scout.at = ahead;
        }
    }

    /// Lets a scout decide again. Between two tiles it goes on to the next one
    /// first. Returns what it now sees.
    fn send(&mut self, index: usize, now: u64) -> Vec<Hex> {
        let choice = self.choose(index);
        let scout = &mut self.crew_mut()[index];
        let on_the_way = match &scout.task {
            Task::Walk {
                path, since, next, ..
            } => path.first().map(|tile| (*tile, *since, *next)),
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
        if let Some((tile, ..)) = on_the_way {
            path.insert(0, tile);
        }
        let Some(first) = path.first() else {
            return self.arrive(index, now, why);
        };
        let (since, next) = match on_the_way {
            Some((_, since, next)) => (since, next),
            None => {
                let ticks = self.step_ticks(*first, self.scouts().crew[index].hurries);
                (signed(now), now.saturating_add(ticks))
            }
        };
        self.crew_mut()[index].task = Task::Walk {
            why,
            path,
            since,
            next,
        };
        Vec::new()
    }

    /// At the end of its way.
    fn arrive(&mut self, index: usize, now: u64, why: Why) -> Vec<Hex> {
        let at = self.scouts().crew[index].at;
        let sight = self.scout_sight();
        let mut changed = self.reveal_within(at, sight);
        // It came with a full bag. So it digs here once that is empty.
        let later = why == Why::Go && self.has_loose(at);
        let scout = &mut self.crew_mut()[index];
        scout.task = Task::Idle;
        if std::mem::take(&mut scout.sent) {
            self.unload(index);
        }
        match why {
            // Something may have changed on the way.
            Why::Fetch if self.can_dig(index, at) => {
                let until = now.saturating_add(self.dig_ticks(at));
                self.crew_mut()[index].task = Task::Dig { until };
                return changed;
            }
            Why::Fetch | Why::Go => {
                let scout = &mut self.crew_mut()[index];
                if scout.order == Some(at) && !later {
                    scout.order = None;
                    // Not if it has to go home now.
                    scout.roams = scout.bag == 0;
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
        let hurries = self.scouts().crew[index].hurries;
        let after = match &self.scouts().crew[index].task {
            Task::Walk { path, .. } => path
                .get(1)
                .map_or(0, |tile| self.step_ticks(*tile, hurries)),
            _ => 0,
        };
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
                    // Across the water only after going home.
                    let ways = self.dry_ways(at);
                    let waits = self.state().meta.scouts_wait;
                    // Somewhere else, if it was moved while it was digging.
                    let more = if self.scouts().crew[index]
                        .order
                        .map_or(waits, |order| order != at)
                    {
                        None
                    } else if self.can_dig(index, at) {
                        Some(at)
                    } else {
                        self.nearest_ruins(index, &ways, false)
                    };
                    if let Some(ruin) = more {
                        let path = ways.path(ruin);
                        if let Some(first) = path.first() {
                            let next = now.saturating_add(self.step_ticks(*first, hurries));
                            self.crew_mut()[index].task = Task::Walk {
                                why: Why::Fetch,
                                path,
                                since: signed(now),
                                next,
                            };
                        } else {
                            changed.extend(self.arrive(index, now, Why::Fetch));
                        }
                        return changed;
                    }
                }
                changed.extend(self.send(index, now));
                changed
            }
            Task::Walk {
                why,
                path,
                since,
                next,
            } => {
                let (why, at) = (*why, path.remove(0));
                *since = signed(*next);
                *next = next.saturating_add(after);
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
                let sent = self.scouts().crew[index].sent;
                if (why == Why::Carry || sent) && self.is_owned_tile(at) {
                    self.unload(index);
                }
                // With room in its bag, it may dig where it goes.
                let unloaded = sent && self.scouts().crew[index].bag == 0;
                let pointless = match why {
                    _ if unloaded => true,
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

    /// Why this scout can't be sent to a tile.
    pub(crate) fn check_move(&self, scout: u32, tile: Hex) -> Result<(), Reason> {
        let index = usize::try_from(scout).unwrap_or(usize::MAX);
        let Some(scout) = self.scouts().crew.get(index) else {
            return Err(Reason::NoScouts);
        };
        if !self.is_revealed(tile) {
            return Err(Reason::Hidden);
        }
        if scout.order == Some(tile) {
            return Err(Reason::AlreadyOrdered);
        }
        if !self.can_walk(tile) || self.ways(scout.base()).steps(tile).is_none() {
            return Err(Reason::NoWay);
        }
        Ok(())
    }

    /// It goes right away. What it was digging out stays there, and what it
    /// carries comes home after that.
    pub(crate) fn move_scout(&mut self, scout: u32, tile: Hex) -> Vec<Hex> {
        let index = usize::try_from(scout).unwrap_or(usize::MAX);
        let now = self.state().run.tick;
        // It takes over the order if it waits or another scout has it.
        self.scouts_mut().orders.retain(|order| *order != tile);
        let mut crew = self.scouts().crew.iter();
        let other = crew.position(|scout| scout.order == Some(tile));
        let other = other.filter(|other| self.crew_mut()[*other].lose_order());
        let scout = &mut self.crew_mut()[index];
        scout.take_order(tile);
        let mut changed = Vec::new();
        let digs = matches!(scout.task, Task::Dig { .. });
        if !digs || scout.at != tile {
            if digs {
                scout.task = Task::Idle;
            }
            scout.sent = scout.bag > 0;
            self.turn_around(index, tile);
            changed.extend(self.send(index, now));
        }
        if let Some(other) = other {
            changed.extend(self.send(other, now));
        }
        changed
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
            self.crew_mut()[index].take_order(tile);
            return Vec::new();
        }
        let free = crew.enumerate().filter(|(_, scout)| scout.is_free());
        let ways = |from| self.ways_for(from, true);
        let ticks = |scout: &Scout| scout.quickest(now, |from| ways(from).ticks(tile));
        let nearest = free.filter_map(|(index, scout)| Some((ticks(scout)?.0, index)));
        let Some((_, index)) = nearest.min() else {
            self.scouts_mut().orders.push(tile);
            return Vec::new();
        };
        self.crew_mut()[index].take_order(tile);
        self.turn_around(index, tile);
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
        if self.crew_mut()[index].lose_order() {
            self.send(index, now)
        } else {
            Vec::new()
        }
    }

    /// How long each tile takes that this scout can be sent to.
    pub fn step_times(&self, scout: u32) -> BTreeMap<Hex, StepTime> {
        let index = usize::try_from(scout).unwrap_or(usize::MAX);
        let Some(scout) = self.scouts().crew.get(index) else {
            return BTreeMap::new();
        };
        let ways = self.ways_for(scout.base(), true);
        let map = self.state().run.map.keys();
        map.filter(|tile| self.is_revealed(**tile) && ways.steps(**tile).is_some())
            .map(|tile| {
                let time = StepTime {
                    ticks: self.step_ticks(*tile, true),
                    swims: self.swims(*tile),
                    dig_ticks: self.has_loose(*tile).then(|| self.dig_ticks(*tile)),
                };
                (*tile, time)
            })
            .collect()
    }

    /// What sending the nearest scout to a tile now would take. An estimate,
    /// because it may be busy first. `None` if no scout can go there.
    pub fn trip(&self, tile: Hex) -> Option<Trip> {
        if !self.is_revealed(tile) || !self.can_walk(tile) {
            return None;
        }
        let back = self.ways_for(tile, true);
        let crew = &self.scouts().crew;
        let any_free = crew.iter().any(Scout::is_free);
        let crew = crew.iter().filter(|scout| !any_free || scout.is_free());
        // The same way as back, but a step takes as long as the tile that it
        // leads to says.
        let step = |onto| self.step_ticks(onto, true);
        let from = |start: Hex| Some(back.ticks(start)? + step(tile) - step(start));
        let now = self.state().run.tick;
        let there = crew.filter_map(|scout| Some(scout.quickest(now, from)?.0));
        let mut ticks = there.min()?;
        let relics = self.loose(tile).map_or(0, |loose| loose.left);
        let relics = relics.min(self.room());
        let mut dig_ticks = 0_u64;
        if relics > 0 {
            let first = self.dig_ticks(tile);
            let gone = self.scouts().dug.get(&tile).copied().unwrap_or(0);
            let each = first / (u64::from(gone) + 1);
            for number in 0..u64::from(relics) {
                dig_ticks = dig_ticks.saturating_add(first + each * number);
            }
            let home = self.way_home(tile, &back)?;
            let walk = self.walk_ticks(&home, true);
            ticks = ticks.saturating_add(dig_ticks).saturating_add(walk);
        }
        Some(Trip {
            ticks,
            dig_ticks,
            relics,
        })
    }

    /// `None` without scouts.
    pub(crate) fn scouts_view(&self) -> Option<ScoutsView> {
        let scouts = self.scouts();
        if scouts.crew.is_empty() {
            return None;
        }
        let now = self.state().run.tick;
        // From where it is until it has carried home what is in its bag.
        let until_home = |scout: &Scout| {
            if scout.bag == 0 {
                return None;
            }
            let (left, from) = match &scout.task {
                Task::Idle => return None,
                Task::Dig { until } => (until.saturating_sub(now), scout.at),
                Task::Walk {
                    path, next, why, ..
                } => {
                    // It unloads on the way, if that leads over your land.
                    let owned = path.iter().position(|tile| self.is_owned_tile(*tile));
                    let steps = owned.filter(|_| scout.sent).map(|last| last + 1);
                    let path = &path[..steps.unwrap_or(path.len())];
                    let why = if steps.is_some() { &Why::Carry } else { why };
                    let more = self.walk_ticks(path.get(1..)?, scout.hurries);
                    let walk = next.saturating_sub(now).saturating_add(more);
                    let end = path.last().copied()?;
                    if *why == Why::Fetch {
                        (walk.saturating_add(self.dig_ticks(end)), end)
                    } else {
                        (walk, end)
                    }
                }
            };
            let home = self.way_home(from, &self.ways(from))?;
            Some(left.saturating_add(self.walk_ticks(&home, scout.hurries)))
        };
        let view = |scout: &Scout| {
            let (doing, path, next) = match &scout.task {
                Task::Idle => (Doing::Idle, Vec::new(), None),
                Task::Dig { until } => (Doing::Dig, Vec::new(), Some(*until)),
                Task::Walk {
                    why, path, next, ..
                } => {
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
            // Not from the rules, because your land may have grown since.
            let step_ticks = match &scout.task {
                Task::Walk { since, next, .. } => {
                    u64::try_from(signed(*next).saturating_sub(*since)).ok()
                }
                _ => None,
            };
            let more = self.walk_ticks(path.get(1..).unwrap_or_default(), scout.hurries);
            let next_tile = path.first().unwrap_or(&scout.at);
            ScoutView {
                at: scout.at,
                swims: (self.swims(scout.at), self.swims(*next_tile)),
                doing,
                next_in_ticks,
                step_ticks,
                done_in_ticks: next_in_ticks.map(|ticks| ticks.saturating_add(more)),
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
            let gone = then.saturating_sub(now);
            match &mut scout.task {
                Task::Idle => {}
                Task::Walk { since, next, .. } => {
                    *since = since.saturating_sub(signed(gone));
                    *next = next.saturating_sub(gone);
                }
                Task::Dig { until } => *until = until.saturating_sub(gone),
            }
        }
        changed
    }
}

#[cfg(test)]
mod tests;
