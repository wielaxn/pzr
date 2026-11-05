//! The world: everything one simulation owns, and the fixed tick that advances it.
//!
//! A tick runs the [`Phase`](crate::Phase) functions in the fixed order written in [`World::step`]. After each
//! phase the deferred commands are applied (the phase boundary), then the hooks for that point run. A headless
//! run is [`World::run_ticks`]: the same seed and the same hooks give the same world after the same number of
//! ticks, whatever the machine or thread timing. How many ticks make a second depends on the world's
//! [`SimMode`].

use pz_core::{CoreError, GameTime, Tick, TickRate, WorldRng};
use pz_entities::{Commands, DirtySets, Entities, EntityId, EntityKind};

use crate::context::PhaseContext;
use crate::hooks::{Hook, HookPoint, Hooks};
use crate::mode::SimMode;
use crate::phases::{self, Phase};

/// What a world starts from.
#[derive(Clone, Copy, Debug)]
pub struct WorldConfig {
	/// Which loop this world stands for; it sets the tick rate.
	pub mode: SimMode,
	/// Seed of every random stream in the world. A run records it so a failure can be replayed.
	pub seed: u64,
	/// The in-game clock at tick 0.
	pub start_time: GameTime,
}

/// Everything the phases read and write, apart from the hooks.
struct WorldState {
	entities: Entities,
	commands: Commands,
	dirty: DirtySets,
	rng: WorldRng,
	game_time: GameTime,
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
			rng: &mut self.rng,
			game_time: &mut self.game_time,
			tick: self.tick,
			tick_rate: self.tick_rate,
			world_seed: self.seed,
			stream_key,
		}
	}

	/// Moves the in-game clock by one tick's share and counts the tick.
	fn finish_tick(&mut self) {
		self.game_time = self.game_time.after_tick(self.tick_rate);
		self.tick = self.tick.next();
	}

	/// The phase boundary: recorded structural changes take effect.
	fn apply_boundary(&mut self) {
		self.entities.apply(&mut self.commands);
	}
}

/// One simulation: its entities, clock, random streams and hooks.
pub struct World {
	state: WorldState,
	hooks: Hooks,
}

impl World {
	/// A world with no entities at tick 0.
	pub fn new(config: WorldConfig) -> Self {
		World {
			state: WorldState {
				entities: Entities::new(),
				commands: Commands::new(),
				dirty: DirtySets::new(),
				rng: WorldRng::from_seed(config.seed),
				game_time: config.start_time,
				tick: Tick(0),
				tick_rate: config.mode.tick_rate(),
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

	/// The in-game clock.
	pub fn game_time(&self) -> GameTime {
		self.state.game_time
	}

	/// Every entity, for reading between ticks.
	pub fn entities(&self) -> &Entities {
		&self.state.entities
	}

	/// Every entity, for setup and tests between ticks. Inside a tick, use the phase context.
	pub fn entities_mut(&mut self) -> &mut Entities {
		&mut self.state.entities
	}

	/// Takes the entities of one kind that changed since the last call and are still alive, for the replication
	/// step between ticks.
	pub fn take_dirty(&mut self, kind: EntityKind) -> Vec<EntityId> {
		self.state.dirty.take_live(kind, &self.state.entities)
	}

	/// Registers code to run at a hook point, after the hooks already registered there.
	pub fn on(&mut self, point: HookPoint, hook: Hook) {
		self.hooks.register(point, hook);
	}

	/// Runs one tick.
	pub fn step(&mut self) {
		self.run_hook_point(HookPoint::TickStart);
		self.run_phase(Phase::Climate, phases::climate);
		self.run_phase(Phase::World, phases::world);
		self.run_phase(Phase::Light, phases::light);
		self.run_phase(Phase::Nav, phases::nav);
		self.run_phase(Phase::Items, phases::items);
		self.run_phase(Phase::Actors, phases::actors);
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
