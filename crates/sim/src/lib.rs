//! Composition of the domains: the tick loop, the hand-ordered update phases and events. No Lua, no I/O.
//!
//! - [`World`] owns the entities, the tick counter, the game clock, the options and tunables the rules read, the
//!   item store and the random streams, and runs the fixed tick with [`World::step`] or, for a headless run,
//!   [`World::run_ticks`] and [`World::run_seconds`]. The tick rate belongs to the world and follows its
//!   [`SimMode`]: 10 per second for a server, 60 for a client or a solo game.
//! - [`WorldClock`] is the game clock, with the calendar date and the start fields ([`ClockStart`]); [`UpdatePacing`] works out each update's multiplier ([`multiplier`]).
//! - [`SimOptions`] and [`SimTunables`] are the typed options and the Lua-table numbers the rules read.
//! - [`character`]: a character is an entity made of `pz-actors` components and an inventory container of
//!   `pz-items`; the Characters phase updates all of them.
//! - [`shutoff`]: the day the public water, electricity and alarm batteries stop, drawn when a world begins.
//! - [`Phase`] lists the update phases in the order a tick runs them. Each is a plain function over a
//!   [`PhaseContext`]; there is no scheduler.
//! - Deferred structural changes are applied at the boundary after every phase.
//! - [`PathService`]: characters ask for routes and get the answer a few updates later ([`World::request_path`]; the Nav phase hands the
//!   answers back).
//! - [`NoiseQueue`]: the sounds posted and not yet heard; the Zombies phase hands them to the zombies ([`World::post_sound`]). The Zombies
//!   phase runs the zombie rules of `pz-zombies` over every zombie entity ([`World::spawn_zombie`]).
//! - [`PopulationService`]: the zombie population of the world (spec `sim/zombie-population.md`), set with [`World::enable_population`]; the
//!   Zombies phase gives it the players' loaded areas and the world age before the zombies move.
//! - [`HookPoint`] names the places where Lua callbacks will run. Each is a sync point.
//!
//! Done so far: the clock, the characters phase (body statistics, moodles, carrying capacity of an idle awake
//! character: spec `sim/body-skills.md`), items, containers and free-standing fluid containers, the movement phase (walk,
//! run and walk-injury speed variables from the character's state: spec `sim/movement-combat.md` V1 to V12), the combat
//! rules the world holds (live combat configuration, critical chance, jam check) and [`collision`] (whether a
//! character can step or climb across an edge between squares). The other phases
//! are empty placeholders for the domain crates to fill in.

pub mod character;
mod clock;
pub mod collision;
mod context;
mod error;
mod fluids;
mod hooks;
mod mode;
pub mod multiplier;
mod noise;
mod options;
mod paths;
mod population;
mod phases;
pub mod shutoff;
mod tunables;
mod world;
mod zombie_desk;

// The date a clock holds and the fields of its calendar object are named in the clock's methods.
pub use clock::{ClockStart, DEFAULT_DAY_LENGTH_MINUTES, WorldClock};
pub use context::PhaseContext;
pub use error::SimError;
pub use fluids::{FluidTankId, FluidTanks};
pub use hooks::{Hook, HookPoint};
pub use mode::SimMode;
pub use multiplier::{FrameTimeMultiplier, SmoothedUpdateRate, UpdatePacing};
pub use noise::NoiseQueue;
pub use options::{OptionSource, SimOptions};
pub use paths::{PathAnswered, PathService, PathTicket};
pub use population::PopulationService;
pub use phases::{PHASE_COUNT, Phase};
pub use pz_core::{CalendarDate, CalendarFields};
pub use tunables::{SimTunables, TableLookup, TunablesError};
pub use world::combat::AttackTarget;
pub use world::{World, WorldConfig, WorldSetup};
