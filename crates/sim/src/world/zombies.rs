//! Zombies of a world: making them, posting the sounds they hear, reading what they do, and the Zombies phase that updates them
//! (`pz-zombies`, design `docs/design/zombies.md`).

use pz_actors::placement::{Facing, Position};
use pz_core::Tick;
use pz_entities::{Commands, Handle, ZombieKind};
use pz_zombies::{Goal, Mind, Phase, Sound, ZombieLore, ZombieState, ZombieStats, ZombieTick};

use super::World;
use crate::context::PhaseContext;
use crate::error::SimError;
use crate::population::PopulationService;
use crate::zombie_desk::ZombieDesk;

impl World {
	/// Spawns a zombie between ticks. Its speed, sight, hearing and strength are drawn from the options and the world's own random
	/// stream; it stands idle, facing `facing`.
	pub fn spawn_zombie(
		&mut self,
		lore: &ZombieLore,
		crawler: bool,
		position: Position,
		facing: Facing,
	) -> Handle {
		let state = &mut self.state;
		let bundle = state
			.zombies
			.new_zombie(lore, crawler, position, facing, &mut state.rng);
		let handle = state.entities.spawn::<ZombieKind, _>(bundle);
		state.dirty.mark(handle);
		handle
	}

	/// Gives an existing character a place to stand, so that zombies can notice and follow it.
	pub fn place_character(&mut self, handle: Handle, position: Position) -> Result<(), SimError> {
		let id = self.state.entities.resolve(handle)?;
		let mut commands = Commands::new();
		commands.insert(id, position);
		self.state.entities.apply(&mut commands);
		Ok(())
	}

	/// Moves a character or zombie that has a place to a new one, between ticks.
	pub fn set_position(&mut self, handle: Handle, position: Position) -> Result<(), SimError> {
		*self.state.entities.get_mut_by_handle::<Position>(handle)? = position;
		self.state.dirty.mark(handle);
		Ok(())
	}

	/// Makes a zombie notice a player at once, as a script does: it takes the player as its target and walks, whatever it could see.
	pub fn make_zombie_notice(&mut self, zombie: Handle, player: Handle) -> Result<(), SimError> {
		let mind = self.state.entities.get_mut_by_handle::<Mind>(zombie)?;
		mind.goal = Goal::Target(player);
		mind.phase = Phase::Walking;
		mind.route = None;
		Ok(())
	}

	/// Gives the world a zombie population: from the next Zombies phase, the players' loaded areas are populated, left and loaded again as
	/// the spec says.
	pub fn enable_population(&mut self, population: PopulationService) {
		self.state.population = Some(population);
	}

	/// The zombie population, when the world has one.
	pub fn population(&self) -> Option<&PopulationService> {
		self.state.population.as_ref()
	}

	/// Posts a sound; the next Zombies phase lets the zombies that are free respond to it.
	pub fn post_sound(&mut self, sound: Sound) {
		self.state.noise.post(sound);
	}

	/// Where a zombie or character stands.
	pub fn position(&self, handle: Handle) -> Result<Position, SimError> {
		Ok(*self.state.entities.get_by_handle::<Position>(handle)?)
	}

	/// What a zombie is like.
	pub fn zombie_stats(&self, handle: Handle) -> Result<ZombieStats, SimError> {
		Ok(*self.state.entities.get_by_handle::<ZombieStats>(handle)?)
	}

	/// A copy of what a zombie is doing: its goal, phase and route.
	pub fn zombie_mind(&self, handle: Handle) -> Result<Mind, SimError> {
		let mind = self.state.entities.get_by_handle::<Mind>(handle)?;
		Ok(Mind::clone(&mind))
	}

	/// The name the game gives to what the zombie is doing now.
	pub fn zombie_state(&self, handle: Handle) -> Result<ZombieState, SimError> {
		let mind = self.state.entities.get_by_handle::<Mind>(handle)?;
		let pathfind_s = self.state.zombies.tunables().follow.no_route_pathfind_s;
		let pathfind_ticks =
			Tick::from_seconds(pathfind_s, self.state.tick_rate).map_or(0, |t| t.0);
		Ok(mind.state(self.state.tick, pathfind_ticks))
	}

	/// How many sounds wait to be heard.
	pub fn sounds_waiting(&self) -> usize {
		self.state.noise.len()
	}
}

/// The Zombies phase: takes the posted sounds, runs every zombie one update, posts the sounds the zombies made.
pub(crate) fn zombies_phase(ctx: &mut PhaseContext<'_>) {
	if let Some(population) = ctx.population.as_mut() {
		population.update(
			ctx.entities,
			ctx.world_view,
			ctx.zombies,
			ctx.clock.age_hours(),
		);
	}
	let rng_seed = ctx.phase_seed();
	let sounds = ctx.noise.take_all();
	let mut desk = ZombieDesk {
		service: &mut *ctx.paths,
		world: ctx.world_view,
		now: ctx.tick,
	};
	let input = ZombieTick {
		tick: ctx.tick,
		rate: ctx.tick_rate,
		rng_seed,
		world: ctx.world_view,
		sounds: &sounds,
	};
	let made = ctx.zombies.update(ctx.entities, &mut desk, &input);
	for sound in made {
		ctx.noise.post(sound);
	}
}
