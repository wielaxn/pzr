//! The update phases, one per planned domain, in the order a tick runs them.
//!
//! Every phase is a plain function that takes the [`PhaseContext`] and returns nothing; structural changes go
//! through `ctx.commands` and are applied at the boundary after the phase. The bodies are empty: each domain
//! crate fills in its own phase when its specs exist, and the order below is provisional until then. Changing
//! the order changes behaviour, so a change to [`Phase::ALL`] needs a note in the ledger
//! ([time and determinism](../../../docs/design/time-and-determinism.md), "Tick phases").

use crate::context::PhaseContext;

/// One step of a tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Phase {
	/// Time of day, seasons, weather and temperature.
	Climate,
	/// Squares, chunks and the objects on them.
	World,
	/// Light propagation and per-square light.
	Light,
	/// Pathfinding and collision queries.
	Nav,
	/// Items, containers and inventories.
	Items,
	/// What every character shares: body, moodles, skills, state machines.
	Actors,
	/// Zombie behaviour, perception and population.
	Zombies,
	/// Animals and their care.
	Animals,
	/// Vehicles, parts and physics.
	Vehicles,
}

/// How many phases a tick has.
pub const PHASE_COUNT: usize = 9;

impl Phase {
	/// Every phase, in the order a tick runs them.
	pub const ALL: [Phase; PHASE_COUNT] = [
		Phase::Climate,
		Phase::World,
		Phase::Light,
		Phase::Nav,
		Phase::Items,
		Phase::Actors,
		Phase::Zombies,
		Phase::Animals,
		Phase::Vehicles,
	];

	/// Position of this phase in [`Phase::ALL`].
	pub const fn index(self) -> usize {
		self as usize
	}

	/// The number that keeps this phase's worker random streams apart from the other phases'. Hook points use
	/// keys from 100 up, so they never collide with these.
	pub(crate) const fn stream_key(self) -> u64 {
		1 + self.index() as u64
	}

	/// The phase's name as it appears in logs and the profiler.
	pub const fn name(self) -> &'static str {
		match self {
			Phase::Climate => "climate",
			Phase::World => "world",
			Phase::Light => "light",
			Phase::Nav => "nav",
			Phase::Items => "items",
			Phase::Actors => "actors",
			Phase::Zombies => "zombies",
			Phase::Animals => "animals",
			Phase::Vehicles => "vehicles",
		}
	}
}

/// Climate phase. Empty until the climate spec is implemented.
pub fn climate(_ctx: &mut PhaseContext<'_>) {}

/// World phase. Empty until the world spec is implemented.
pub fn world(_ctx: &mut PhaseContext<'_>) {}

/// Light phase. Empty until the light spec is implemented.
pub fn light(_ctx: &mut PhaseContext<'_>) {}

/// Navigation phase. Empty until the navigation spec is implemented.
pub fn nav(_ctx: &mut PhaseContext<'_>) {}

/// Items phase. Empty until the item spec is implemented.
pub fn items(_ctx: &mut PhaseContext<'_>) {}

/// Actors phase. Empty until the actor spec is implemented.
pub fn actors(_ctx: &mut PhaseContext<'_>) {}

/// Zombies phase. Empty until the zombie spec is implemented.
pub fn zombies(_ctx: &mut PhaseContext<'_>) {}

/// Animals phase. Empty until the animal spec is implemented.
pub fn animals(_ctx: &mut PhaseContext<'_>) {}

/// Vehicles phase. Empty until the vehicle spec is implemented.
pub fn vehicles(_ctx: &mut PhaseContext<'_>) {}
