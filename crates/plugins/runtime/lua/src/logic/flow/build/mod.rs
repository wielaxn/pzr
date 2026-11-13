//! The world build behind the loading screen (spec/sim/live-start.md LS3, LS7, LS8, LS12): its steps in the stock's order, the work that does not wait
//! for the Lua on a thread of its own, and the events each step fires.

mod advance;
mod build_step;
mod tile_definitions;
mod worker;
mod world_build;
mod world_job;

pub use world_build::WorldBuild;
