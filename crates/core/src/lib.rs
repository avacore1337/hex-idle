//! The game simulation. No I/O, no clock, no floats.

mod amount;
mod data;
#[cfg(feature = "dev")]
mod dev;
mod export;
mod game;
mod hex;
mod income;
mod map;
mod rescue;
mod save;
mod tutorial;
mod upgrades;
mod wiki;

pub use amount::Amount;
pub use data::{
    Boost, Building, BuildingTable, Buildings, Claim, CoreLevel, Costs, DataError, DataFiles,
    Economy, Faith, GameData, Growth, LaterUpgrades, Levels, MapSpec, Maps, PerResource, River,
    Ruins, RuinsPrize, SailMinimum, SourceData, Tables, Terrain, Terrains, TownHall, Trades,
    Watchtower,
};
#[cfg(feature = "dev")]
pub use dev::{Cheat, Inspection, Preset};
pub use export::{pack, unpack};
#[cfg(feature = "dev")]
pub use game::Waited;
pub use game::{
    Action, BuildingView, CoreView, Diff, Game, Preview, Reason, Relics, TileView, Totals,
    UnknownMap,
};
pub use hex::Hex;
pub use map::{Map, generate};
pub use rescue::{MissingMap, Opened, Rescued, Saved};
pub use save::{LoadError, Replay, Step};
pub use tutorial::{BuildGoal, Goal, StepView, Tutorial, TutorialStep, TutorialView};
pub use upgrades::{
    Bonuses, Effect, ExtraTerrain, Fit, ForBuilding, ForBuildings, Shrine, Spending, Upgrade,
    UpgradePlace, UpgradeView, Upgrades,
};
pub use wiki::Wiki;

/// Simulation steps per second of game time.
pub const TICKS_PER_SECOND: i64 = 10;
