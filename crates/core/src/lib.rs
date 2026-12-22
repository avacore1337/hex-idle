//! The game simulation. No I/O, no clock, no floats.

mod amount;
mod data;

pub use amount::Amount;
pub use data::{
    Building, BuildingTable, Buildings, Claim, Costs, DataError, DataFiles, Economy, GameData,
    Growth, PerResource, Reset, SourceData, Tables,
};

/// Simulation steps per second of game time.
pub const TICKS_PER_SECOND: i64 = 10;
