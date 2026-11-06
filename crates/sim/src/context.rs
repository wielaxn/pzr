//! What a phase or a hook is given to work with.

use pz_actors::combat::CombatConfig;
use pz_actors::movement::MovementQuirks;
use pz_core::{Tick, TickRate, WorldRng};
use pz_entities::{Commands, DirtySets, Entities};
use pz_items::inventory::ItemStore;
use pz_world::WorldView;
use pz_world::edit::WorldCommands;
use pz_zombies::ZombieSystem;

use crate::clock::WorldClock;
use crate::noise::NoiseQueue;
use crate::options::SimOptions;
use crate::paths::PathService;
use crate::population::PopulationService;
use crate::tunables::SimTunables;

/// The parts of the world a phase may use, borrowed for the length of one phase or one hook.
///
/// Everything a phase reads or writes comes in through here: no globals, no hidden state. Random numbers come
/// from [`rng`](PhaseContext::rng) in a sequential phase and from [`worker_rng`](PhaseContext::worker_rng) in
/// a parallel one.
pub struct PhaseContext<'w> {
	/// Every entity and its components.
	pub entities: &'w mut Entities,
	/// Structural changes recorded by this phase; applied at the boundary after it.
	pub commands: &'w mut Commands,
	/// Which entities changed, per kind, for replication.
	pub dirty: &'w mut DirtySets,
	/// The squares, objects, rooms and buildings, read-only. It can be shared between the workers of a parallel phase.
	pub world_view: &'w (dyn WorldView + Sync),
	/// Edits of the squares recorded by this phase; applied at the boundary after it, in the order recorded. A parallel phase
	/// gives each worker its own list and joins them with `WorldCommands::merge_workers`.
	pub world_commands: &'w mut WorldCommands,
	/// Route requests of the characters and their answers. A phase asks with `paths.request(world_view, tick, ...)`; the Nav phase
	/// hands the answers back.
	pub paths: &'w mut PathService,
	/// The sounds posted and not yet heard. Anything that makes a noise posts here; the Zombies phase takes them.
	pub noise: &'w mut NoiseQueue,
	/// The zombie rules and their numbers.
	pub zombies: &'w ZombieSystem,
	/// The zombie population, when the world has one (see `World::enable_population`).
	pub population: &'w mut Option<PopulationService>,
	/// The world's own random stream, for sequential phases only.
	pub rng: &'w mut WorldRng,
	/// Every item and container, including the characters' inventories.
	pub items: &'w mut ItemStore,
	/// The in-game clock.
	pub clock: &'w mut WorldClock,
	/// The sandbox and server options the rules read.
	pub options: &'w SimOptions,
	/// The gameplay numbers copied from the Lua table at start-up.
	pub tunables: &'w SimTunables,
	/// The combat configuration, read live by the combat rules (movement-combat C1).
	pub combat_config: &'w CombatConfig,
	/// Which oddities of the speed variables are kept.
	pub movement_quirks: &'w MovementQuirks,
	/// The raw multiplier of this tick's update (`getMultiplier`): how much game time and body change one update
	/// stands for ([frame-time multiplier](../../../spec/time/frame-time-multiplier.md)).
	pub raw_multiplier: f64,
	/// The tick being run.
	pub tick: Tick,
	/// Ticks per wall-clock second in this world. Rules are per second, so a rule that moves something per
	/// tick divides its per-second amount by this.
	pub tick_rate: TickRate,
	pub(crate) world_seed: u64,
	pub(crate) stream_key: u64,
}

impl PhaseContext<'_> {
	/// The generator of one worker of a parallel phase.
	///
	/// `stable_index` must not depend on thread scheduling: an entity slot or a chunk id, never a thread
	/// number. The stream differs from tick to tick and from phase to phase, and the same world seed, tick,
	/// phase and index always give the same draws.
	pub fn worker_rng(&self, stable_index: u64) -> WorldRng {
		WorldRng::for_stream(self.phase_seed(), stable_index)
	}

	/// The seed that [`worker_rng`](PhaseContext::worker_rng) derives its streams from: one per tick and phase. A phase that needs a
	/// stream for each of many things while it borrows the context for something else takes the seed first.
	pub fn phase_seed(&self) -> u64 {
		let tick_seed = derive_seed(self.world_seed, self.tick.0);
		derive_seed(tick_seed, self.stream_key)
	}
}

/// A new seed derived from `seed` and a number, so that neighbouring numbers give unrelated seeds.
fn derive_seed(seed: u64, number: u64) -> u64 {
	WorldRng::for_stream(seed, number).next_u64()
}
