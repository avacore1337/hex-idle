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
mod save;

pub use amount::Amount;
pub use data::{
    Boost, Building, BuildingTable, Buildings, Claim, Costs, DataError, DataFiles, Economy,
    GameData, Growth, LaterUpgrades, MapSpec, Maps, PerResource, Reset, SourceData, Tables,
    Terrain, Terrains,
};
#[cfg(feature = "dev")]
pub use dev::{Cheat, Inspection, Preset};
pub use export::{pack, unpack};
pub use game::{Action, BuildingView, Diff, Game, Reason, TileView, UnknownMap};
pub use hex::Hex;
pub use map::{Map, generate};
pub use save::{LoadError, Replay, Step};

/// Simulation steps per second of game time.
pub const TICKS_PER_SECOND: i64 = 10;
