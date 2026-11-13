//! The zombie population: how many zombies there are in the loaded area, where, of which kind, and how they come and go as
//! areas are loaded, left and loaded again (spec `sim/zombie-population.md`, ledger `sim.population.*`).
//!
//! - [`PopulationSystem`]: the thin wrapper that reads the zombies, runs the rules and applies the changes; [`PopulationState`] is
//!   what is remembered; the rules are the free functions below and the steps of [`PopulationState::step`].
//! - [`amount`]: how many zombies a chunk gets (intensity, options, world day). [`outfits`]: which outfit. [`indoor`]: room groups.
//!   [`ground`]: open squares and walls. [`spawn`]: making one zombie. [`area`]: the loaded area of players.
//! - [`options`] and [`tunables`]: the sandbox options and the measured numbers, every one with its rule.
//!
//! Open rules are named parameters in [`tunables`], each with the rule id of the question in `spec/QUESTIONS.md`.

pub mod amount;
pub mod area;
pub mod ground;
pub mod indoor;
pub mod look;
pub mod options;
pub mod outfits;
pub mod sandbox_source;
pub mod spawn;
mod streams;
mod system;
pub mod tunables;

pub use area::LoadedAreaShape;
pub use look::{Outfit, SitsAgainstWall, ZombieHealth, ZombieLook, ZombieRecord};
pub use options::{Distribution, OptionLookup, PopulationOptions};
pub use spawn::NewZombie;
pub use system::{
	Changes, ConsoleEvent, PopulationEnv, PopulationReport, PopulationState, PopulationSystem,
	Rules, StepContext, ZombieSnapshot, chunk_of_position, unknown_look,
};
pub use tunables::PopulationTunables;

#[cfg(test)]
mod tests;
