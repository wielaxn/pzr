//! The world: everything one simulation owns, and the fixed tick that advances it.
//!
//! A tick runs the [`Phase`](crate::Phase) functions in the fixed order written in [`World::step`]. After each
//! phase the deferred commands are applied (the phase boundary), then the hooks for that point run. A headless
//! run is [`World::run_ticks`]: the same seed and the same hooks give the same world after the same number of
//! ticks, whatever the machine or thread timing. How many ticks make a second depends on the world's
//! [`SimMode`].
//!
//! Besides the entities the world owns the game clock, the options and tunables the rules read, the item store with
//! every inventory, and the free-standing fluid containers. The methods that change a character, make items or
//! move the clock outside a tick are in the `characters` and `items` modules below.

use std::sync::Arc;
use std::time::Duration;

use pz_actors::combat::CombatConfig;
use pz_actors::movement::MovementQuirks;
use pz_core::{CoreError, GameTime, Tick, TickRate, WorldRng};
use pz_entities::{Commands, DirtySets, Entities, EntityKind, Handle};
use pz_items::environment::ItemEnvironment;
use pz_items::inventory::{AcceptAnything, ItemAcceptor, ItemStore};
use pz_items::quirks::Quirks;
use pz_world::WorldView;
use pz_world::edit::{ChangeLog, EditableWorld, RefusedEdit, WorldCommands};
use pz_world::fake::{FlatWorld, flat_catalog};
use pz_zombies::ZombieSystem;

use crate::clock::WorldClock;
use crate::context::PhaseContext;
use crate::error::SimError;
use crate::fluids::FluidTanks;
use crate::hooks::{Hook, HookPoint, Hooks};
use crate::mode::SimMode;
use crate::multiplier::UpdatePacing;
use crate::noise::NoiseQueue;
use crate::options::SimOptions;
use crate::paths::PathService;
use crate::population::PopulationService;
use crate::phases::{self, Phase};
use crate::tunables::SimTunables;

mod characters;
pub mod combat;
mod items;
mod movement;
mod paths;
pub(crate) mod zombies;

/// What a world starts from.
#[derive(Clone, Copy, Debug)]
pub struct WorldConfig {
	/// Which loop this world stands for; it sets the tick rate.
	pub mode: SimMode,
	/// Seed of every random stream in the world. A run records it so a failure can be replayed.
	pub seed: u64,
	/// The in-game clock at tick 0, as hours of world age (see [`WorldClock`]).
	pub start_time: GameTime,
}

/// The rules' inputs a world starts with, besides its [`WorldConfig`]. `Default` is the stock server with no item
/// scripts loaded.
#[derive(Default)]
pub struct WorldSetup {
	/// The sandbox and server options the rules read.
	pub options: SimOptions,
	/// The gameplay numbers copied from the Lua table at start-up.
	pub tunables: SimTunables,
	/// Which oddities of the original are kept.
	pub quirks: Quirks,
	/// Which oddities of the speed variables are kept (movement-combat V2, V6).
	pub movement_quirks: MovementQuirks,
	/// The item scripts and fluids, needed to make items by name.
	pub item_data: Option<Arc<ItemEnvironment>>,
	/// The squares the phases read and edit. A world with none starts with an empty one.
	pub terrain: Option<Box<dyn EditableWorld>>,
}

/// Everything the phases read and write, apart from the hooks.
struct WorldState {
	entities: Entities,
	commands: Commands,
	dirty: DirtySets,
	terrain: Box<dyn EditableWorld>,
	terrain_commands: WorldCommands,
	/// Edits of the squares that a phase boundary could not apply, oldest first, until someone takes them.
	refused_terrain_edits: Vec<RefusedEdit>,
	paths: PathService,
	noise: NoiseQueue,
	zombies: ZombieSystem,
	population: Option<PopulationService>,
	rng: WorldRng,
	clock: WorldClock,
	pacing: UpdatePacing,
	options: SimOptions,
	tunables: SimTunables,
	combat_config: CombatConfig,
	movement_quirks: MovementQuirks,
	items: ItemStore,
	item_data: Option<Arc<ItemEnvironment>>,
	item_acceptor: Box<dyn ItemAcceptor>,
	tanks: FluidTanks,
	tick: Tick,
	tick_rate: TickRate,
	seed: u64,
}

impl WorldState {
	fn context(&mut self, stream_key: u64) -> PhaseContext<'_> {
		PhaseContext {
			entities: &mut self.entities,
			commands: &mut self.commands,
			dirty: &mut self.dirty,
			world_view: self.terrain.as_ref(),
			world_commands: &mut self.terrain_commands,
			paths: &mut self.paths,
			noise: &mut self.noise,
			zombies: &self.zombies,
			population: &mut self.population,
			rng: &mut self.rng,
			items: &mut self.items,
			clock: &mut self.clock,
			options: &self.options,
			tunables: &self.tunables,
			combat_config: &self.combat_config,
			movement_quirks: &self.movement_quirks,
			raw_multiplier: self.pacing.raw(),
			tick: self.tick,
			tick_rate: self.tick_rate,
			world_seed: self.seed,
			stream_key,
		}
	}

	/// Counts the tick. The clock moved in the clock phase.
	fn finish_tick(&mut self) {
		self.tick = self.tick.next();
	}

	/// The phase boundary: recorded structural changes take effect, the entities' first.
	fn apply_boundary(&mut self) {
		self.entities.apply(&mut self.commands);
		let applied = self
			.terrain
			.apply(&mut self.terrain_commands, &mut self.entities);
		self.refused_terrain_edits.extend(applied.refused);
	}
}

/// One simulation: its entities, clock, random streams and hooks.
pub struct World {
	state: WorldState,
	hooks: Hooks,
}

impl World {
	/// A world with no entities at tick 0, the stock options and the vanilla tunables.
	pub fn new(config: WorldConfig) -> Self {
		World::with_setup(config, WorldSetup::default())
	}

	/// A world with no entities at tick 0 and the given options, tunables and item data.
	pub fn with_setup(config: WorldConfig, setup: WorldSetup) -> Self {
		let tick_rate = config.mode.tick_rate();
		let clock = WorldClock::at_age(
			config.start_time.hours(),
			setup.options.day_length_minutes,
		)
		.expect("the day length of the options is positive: the default is, and a source gives a positive number");
		World {
			state: WorldState {
				entities: Entities::new(),
				commands: Commands::new(),
				dirty: DirtySets::new(),
				terrain: setup
					.terrain
					.unwrap_or_else(|| Box::new(FlatWorld::new(flat_catalog(&[])))),
				terrain_commands: WorldCommands::new(),
				refused_terrain_edits: Vec::new(),
				paths: PathService::new(),
				noise: NoiseQueue::new(),
				zombies: ZombieSystem::default(),
				population: None,
				rng: WorldRng::from_seed(config.seed),
				clock,
				pacing: UpdatePacing::new(config.mode, tick_rate),
				options: setup.options,
				tunables: setup.tunables,
				combat_config: CombatConfig::new(),
				movement_quirks: setup.movement_quirks,
				items: ItemStore::with_tunables(setup.quirks, setup.tunables.items),
				item_data: setup.item_data,
				item_acceptor: Box::new(AcceptAnything),
				tanks: FluidTanks::new(setup.quirks),
				tick: Tick(0),
				tick_rate,
				seed: config.seed,
			},
			hooks: Hooks::default(),
		}
	}

	/// The seed this world was created with.
	pub fn seed(&self) -> u64 {
		self.state.seed
	}

	/// The tick the next call to [`step`](World::step) runs; also the number of ticks run so far.
	pub fn tick(&self) -> Tick {
		self.state.tick
	}

	/// Ticks per wall-clock second in this world.
	pub fn tick_rate(&self) -> TickRate {
		self.state.tick_rate
	}

	/// The in-game clock as hours of world age.
	pub fn game_time(&self) -> GameTime {
		GameTime::from_hours(self.state.clock.age_hours()).unwrap_or_default()
	}

	/// The world clock: night count, hour of day, day length.
	pub fn clock(&self) -> &WorldClock {
		&self.state.clock
	}

	/// Sets the night count and hour of day (a scenario's `set_clock`).
	pub fn set_clock_time(&mut self, nights: i32, hour: f64) {
		self.state.clock.set_time(nights, hour);
	}

	/// The world clock, to change its date and start fields between ticks.
	pub fn clock_mut(&mut self) -> &mut WorldClock {
		&mut self.state.clock
	}

	/// Moves the clock by one update with the raw multiplier now in force, outside a tick (a script's
	/// `GameTime.update`): the time of day, the night count and the date follow, and nothing else does.
	pub fn update_clock(&mut self) {
		self.state.clock.advance(self.state.pacing.raw());
	}

	/// Changes the length of a game day in real minutes.
	pub fn set_day_length_minutes(&mut self, minutes: f64) -> Result<(), SimError> {
		self.state.clock.set_minutes_per_day(minutes)
	}

	/// Makes every update use this raw multiplier (a scenario's `setup.multiplier`), or the worked-out one with `None`.
	pub fn fix_raw_multiplier(&mut self, raw: Option<f64>) {
		self.state.pacing.fix_raw(raw);
	}

	/// The raw multiplier of the update that runs next (`getMultiplier`).
	pub fn raw_multiplier(&self) -> f64 {
		self.state.pacing.raw()
	}

	/// The options the rules read.
	pub fn options(&self) -> &SimOptions {
		&self.state.options
	}

	/// The options the rules read, to change them between ticks.
	pub fn options_mut(&mut self) -> &mut SimOptions {
		&mut self.state.options
	}

	/// The gameplay numbers copied from the Lua table.
	pub fn tunables(&self) -> &SimTunables {
		&self.state.tunables
	}

	/// Every entity, for reading between ticks.
	pub fn entities(&self) -> &Entities {
		&self.state.entities
	}

	/// Every entity, for setup and tests between ticks. Inside a tick, use the phase context.
	pub fn entities_mut(&mut self) -> &mut Entities {
		&mut self.state.entities
	}

	/// The squares and what is on them, for reading between ticks.
	pub fn terrain(&self) -> &dyn WorldView {
		self.state.terrain.as_ref()
	}

	/// The squares, for setup and tests between ticks. Inside a tick, record edits in the phase context.
	pub fn terrain_mut(&mut self) -> &mut dyn EditableWorld {
		self.state.terrain.as_mut()
	}

	/// Takes the changes made to the squares since the last call, for replication and light between ticks.
	pub fn take_terrain_changes(&mut self) -> ChangeLog {
		self.state.terrain.take_changes()
	}

	/// Takes the edits of the squares that were recorded and then refused at a phase boundary (an unloaded chunk, an object that
	/// was not there), oldest first.
	pub fn take_refused_terrain_edits(&mut self) -> Vec<RefusedEdit> {
		std::mem::take(&mut self.state.refused_terrain_edits)
	}

	/// Takes the entities of one kind that changed since the last call and are still alive, for the replication
	/// step between ticks.
	pub fn take_dirty(&mut self, kind: EntityKind) -> Vec<Handle> {
		self.state.dirty.take_live(kind, &self.state.entities)
	}

	/// Registers code to run at a hook point, after the hooks already registered there.
	pub fn on(&mut self, point: HookPoint, hook: Hook) {
		self.hooks.register(point, hook);
	}

	/// Runs one tick that arrives on schedule.
	pub fn step(&mut self) {
		let on_schedule = self.state.pacing.nominal_interval();
		self.step_after_interval(on_schedule);
	}

	/// Runs one tick that came `interval` after the end of the previous one. The tick runs once whatever the
	/// interval (lost updates are not caught up); the interval only changes this update's multiplier, as a stall
	/// does in the original ([frame-time multiplier](../../../spec/time/frame-time-multiplier.md), M1 and M3).
	pub fn step_after_interval(&mut self, interval: Duration) {
		self.state.pacing.observe_interval(interval);
		self.run_hook_point(HookPoint::TickStart);
		self.run_phase(Phase::Clock, phases::clock);
		self.run_phase(Phase::Climate, phases::climate);
		self.run_phase(Phase::World, phases::world);
		self.run_phase(Phase::Light, phases::light);
		self.run_phase(Phase::Nav, phases::nav);
		self.run_phase(Phase::Items, phases::items);
		self.run_phase(Phase::Characters, phases::characters);
		self.run_phase(Phase::Movement, phases::movement);
		self.run_phase(Phase::Zombies, phases::zombies);
		self.run_phase(Phase::Animals, phases::animals);
		self.run_phase(Phase::Vehicles, phases::vehicles);
		self.run_hook_point(HookPoint::TickEnd);
		self.state.finish_tick();
	}

	/// Runs `count` ticks in a row.
	pub fn run_ticks(&mut self, count: u64) {
		for _ in 0..count {
			self.step();
		}
	}

	/// Runs the ticks of `seconds` wall-clock seconds at this world's tick rate, rounded to the nearest tick.
	pub fn run_seconds(&mut self, seconds: f64) -> Result<(), CoreError> {
		let count = Tick::from_seconds(seconds, self.state.tick_rate)?;
		self.run_ticks(count.0);
		Ok(())
	}

	/// Runs ticks until `target` is the next tick to run; does nothing if it already is or has passed.
	pub fn run_until(&mut self, target: Tick) {
		let remaining = target.ticks_since(self.state.tick);
		self.run_ticks(remaining);
	}

	fn run_phase(&mut self, phase: Phase, update: fn(&mut PhaseContext<'_>)) {
		update(&mut self.state.context(phase.stream_key()));
		self.state.apply_boundary();
		self.run_hook_point(HookPoint::AfterPhase(phase));
	}

	fn run_hook_point(&mut self, point: HookPoint) {
		if !self.hooks.has_any_at(point) {
			return;
		}
		self.state.apply_boundary();
		self.hooks
			.run_at(point, &mut self.state.context(point.stream_key()));
		self.state.apply_boundary();
	}
}
