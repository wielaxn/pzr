//! Composition of the domains: the tick loop, the hand-ordered update phases and events. No Lua, no I/O.
//!
//! - [`World`] owns the entities, the tick counter, the in-game clock and the random streams, and runs the
//!   fixed tick with [`World::step`] or, for a headless run, [`World::run_ticks`] and
//!   [`World::run_seconds`]. The tick rate belongs to the world and follows its [`SimMode`]: 10 per second for
//!   a server, 60 for a client or a solo game.
//! - [`Phase`] lists the update phases in the order a tick runs them. Each is a plain function over a
//!   [`PhaseContext`]; there is no scheduler.
//! - Deferred structural changes are applied at the boundary after every phase.
//! - [`HookPoint`] names the places where Lua callbacks will run. Each is a sync point.
//!
//! This crate has no game rules yet: the phases are empty placeholders for the domain crates to fill in.

mod context;
mod hooks;
mod mode;
mod phases;
mod world;

pub use context::PhaseContext;
pub use hooks::{Hook, HookPoint};
pub use mode::SimMode;
pub use phases::{PHASE_COUNT, Phase};
pub use world::{World, WorldConfig};
