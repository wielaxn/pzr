//! The update phases, one per planned domain, in the order a tick runs them.
//!
//! Every phase is a plain function that takes the [`PhaseContext`] and returns nothing; structural changes go
//! through `ctx.commands` and are applied at the boundary after the phase. The clock and characters phases do
//! their work; the others are still empty and each domain crate fills in its own when its specs exist. The order
//! below is provisional until then. Changing the order changes behaviour, so a change to [`Phase::ALL`] needs a
//! note in the ledger
//! ([time and determinism](../../../docs/design/time-and-determinism.md), "Tick phases").

use crate::context::PhaseContext;

/// One step of a tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Phase {
	/// The game clock moves by this update's share.
	Clock,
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
	/// The characters: body statistics, moodles and carrying capacity; later skills and state machines.
	Characters,
	/// The characters' speed variables and injury decay (movement-combat V1 to V12).
	Movement,
	/// Zombie behaviour, perception and population.
	Zombies,
	/// Animals and their care.
	Animals,
	/// Vehicles, parts and physics.
	Vehicles,
}

/// How many phases a tick has.
pub const PHASE_COUNT: usize = 11;

impl Phase {
	/// Every phase, in the order a tick runs them.
	pub const ALL: [Phase; PHASE_COUNT] = [
		Phase::Clock,
		Phase::Climate,
		Phase::World,
		Phase::Light,
		Phase::Nav,
		Phase::Items,
		Phase::Characters,
		Phase::Movement,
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
			Phase::Clock => "clock",
			Phase::Climate => "climate",
			Phase::World => "world",
			Phase::Light => "light",
			Phase::Nav => "nav",
			Phase::Items => "items",
			Phase::Characters => "characters",
			Phase::Movement => "movement",
			Phase::Zombies => "zombies",
			Phase::Animals => "animals",
			Phase::Vehicles => "vehicles",
		}
	}
}

/// Clock phase: the game clock moves by one update's share of game time (spec body-skills B0).
pub fn clock(ctx: &mut PhaseContext<'_>) {
	ctx.clock.advance(ctx.raw_multiplier);
}

/// Climate phase. Empty until the climate spec is implemented.
pub fn climate(_ctx: &mut PhaseContext<'_>) {}

/// World phase. Empty until the world spec is implemented.
pub fn world(_ctx: &mut PhaseContext<'_>) {}

/// Light phase. Empty until the light spec is implemented.
pub fn light(_ctx: &mut PhaseContext<'_>) {}

/// Navigation phase: the route answers that are due this update are handed back (spec navigation N2 and N15).
pub fn nav(ctx: &mut PhaseContext<'_>) {
	ctx.paths.deliver_due(ctx.tick, ctx.entities);
}

/// Items phase. Empty until the item spec is implemented.
pub fn items(_ctx: &mut PhaseContext<'_>) {}

/// Characters phase: every character's body, moodles and carrying capacity, in entity order.
pub fn characters(ctx: &mut PhaseContext<'_>) {
	crate::character::update::characters_phase(ctx);
}

/// Movement phase: every character's walk, run, walk-injury and idle variables, in entity order.
pub fn movement(ctx: &mut PhaseContext<'_>) {
	crate::character::movement_update::movement_phase(ctx);
}

/// Zombies phase: every zombie notices, hears, follows and walks (`pz-zombies`); the sounds posted since the last run are heard.
pub fn zombies(ctx: &mut PhaseContext<'_>) {
	crate::world::zombies::zombies_phase(ctx);
}

/// Animals phase. Empty until the animal spec is implemented.
pub fn animals(_ctx: &mut PhaseContext<'_>) {}

/// Vehicles phase. Empty until the vehicle spec is implemented.
pub fn vehicles(_ctx: &mut PhaseContext<'_>) {}
