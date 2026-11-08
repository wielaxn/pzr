//! A small headless host for zombies: an app with the nav and zombies plugins over a given terrain, and the few calls the harness
//! probes, the tests and the benchmark make (spawn, sound, step, read). It is the headless counterpart of the simulation
//! world for the zombie scenes; it holds no rules.

use pz_actors::placement::{Facing, Position};
use pz_core::{CLIENT_TICK_RATE, CoreError, Tick, TickRate, WorldRng};
use std::collections::BTreeSet;

use pz_entities::hecs::{ComponentError, Entity, With};
use pz_entities::{App, Runner};
use pz_nav::NavPlugin;
use pz_stages::{SimStage, WorldSeedNumber};
use pz_world::ecs::resources::terrain::TerrainWorld;
use pz_world::view::ChunkPos;
use pz_world::{Terrain, WorldPlugin};

use crate::ecs::fight_plugin::ZombieFightPlugin;
use crate::ecs::plugin::ZombiesPlugin;
use crate::ecs::resources::noise_queue::NoiseQueue;
use crate::ecs::resources::population::Population;
use crate::ecs::systems::read_zombies_outside::snapshot_of;
use crate::logic::mind::{Goal, Mind, Phase, ZombieState};
use crate::logic::new_zombie::new_zombie;
use crate::logic::population::{
	PopulationEnv, PopulationReport, PopulationSystem, ZombieLook, chunk_of_position,
};
use crate::logic::sound::Sound;
use crate::logic::stats::{ZombieLore, ZombieStats};
use crate::logic::tunables::ZombieTunables;
use pz_actors::PlayerKind;

/// A world of zombies, players and sounds over a terrain, run on the scheduler.
pub struct ZombieWorld {
	/// The scheduler the plugins run on.
	pub runner: Runner,
	rng: WorldRng,
	rate: TickRate,
}

impl ZombieWorld {
	/// A world over `terrain` at the client's tick rate, whose random draws come from `seed`.
	pub fn new(
		terrain: impl TerrainWorld + 'static,
		seed: u64,
	) -> ZombieWorld {
		ZombieWorld::build(terrain, seed, None, false)
	}

	/// A world like [`new`](ZombieWorld::new) whose zombies also fight: they lunge and attack, are hurt, make wounds and thump what the
	/// clients report (the fight plugin).
	pub fn fighting(
		terrain: impl TerrainWorld + 'static,
		seed: u64,
	) -> ZombieWorld {
		ZombieWorld::build(terrain, seed, None, true)
	}

	/// A world like [`new`](ZombieWorld::new) that also keeps the zombie population of the players' loaded areas.
	pub fn with_population(
		terrain: impl TerrainWorld + 'static,
		seed: u64,
		population: Population,
	) -> ZombieWorld {
		ZombieWorld::build(terrain, seed, Some(population), false)
	}

	fn build(
		terrain: impl TerrainWorld + 'static,
		seed: u64,
		population: Option<Population>,
		fights: bool,
	) -> ZombieWorld {
		let mut app = App::new(&SimStage::ALL);
		if let Some(population) = population {
			app.resources.insert(population);
		}
		app.add_plugin(WorldPlugin::with_terrain(Terrain::new(terrain)));
		app.resources.insert(WorldSeedNumber(seed));
		app.add_plugin(NavPlugin);
		app.add_plugin(ZombiesPlugin);
		if fights {
			app.add_plugin(ZombieFightPlugin);
		}
		let runner = app.finish().expect("the nav, zombies and fight plugins plan");
		ZombieWorld {
			runner,
			rng: WorldRng::from_seed(seed),
			rate: CLIENT_TICK_RATE,
		}
	}

	/// Spawns a zombie between ticks. Its speed, sight, hearing and strength are drawn from the options and the world's own random
	/// stream; it stands idle, facing `facing`.
	pub fn spawn_zombie(
		&mut self,
		lore: &ZombieLore,
		crawler: bool,
		position: Position,
		facing: Facing,
	) -> Entity {
		let tunables = self.runner.resources.read::<ZombieTunables>().expect("tunables");
		let bundle = new_zombie(&tunables, lore, crawler, position, facing, &mut self.rng);
		drop(tunables);
		self.runner.world.spawn(bundle)
	}

	/// Spawns a player standing at `position`.
	pub fn spawn_player(
		&mut self,
		position: Position,
	) -> Entity {
		self.runner.world.spawn((PlayerKind, position))
	}

	/// Moves a character or zombie that has a place to a new one, between ticks.
	pub fn set_position(
		&mut self,
		who: Entity,
		position: Position,
	) -> Result<(), ComponentError> {
		*self.runner.world.get::<&mut Position>(who)? = position;
		Ok(())
	}

	/// Makes a zombie notice a player at once, as a script does: it takes the player as its target and walks, whatever it could see.
	pub fn make_zombie_notice(
		&mut self,
		zombie: Entity,
		player: Entity,
	) -> Result<(), ComponentError> {
		let mut mind = self.runner.world.get::<&mut Mind>(zombie)?;
		mind.goal = Goal::Target(player);
		mind.phase = Phase::Walking;
		mind.route = None;
		Ok(())
	}

	/// Posts a sound; the next Zombies stage lets the zombies that are free respond to it.
	pub fn post_sound(
		&mut self,
		sound: Sound,
	) {
		let mut queue = self.runner.resources.write::<NoiseQueue>().expect("noise queue");
		queue.post(sound);
	}

	/// How many sounds wait to be heard.
	pub fn sounds_waiting(&self) -> usize {
		let queue = self.runner.resources.read::<NoiseQueue>().expect("noise queue");
		queue.len()
	}

	/// The tick the next call to [`step`](ZombieWorld::step) runs; also the number of ticks run so far.
	pub fn tick(&self) -> Tick {
		Tick(self.runner.ticks())
	}

	/// Runs one tick.
	pub fn step(&mut self) {
		self.runner.tick();
	}

	/// Runs `count` ticks in a row.
	pub fn run_ticks(
		&mut self,
		count: u64,
	) {
		for _ in 0..count {
			self.step();
		}
	}

	/// Runs the ticks of `seconds` wall-clock seconds at this world's tick rate, rounded to the nearest tick.
	pub fn run_seconds(
		&mut self,
		seconds: f64,
	) -> Result<(), CoreError> {
		let count = Tick::from_seconds(seconds, self.rate)?;
		self.run_ticks(count.0);
		Ok(())
	}

	/// A hash of everything the Zombies stage can change: every entity with a place, in entity order, with its facing and mind, and the
	/// sounds waiting. Two runs of the same scene give the same hash exactly when they agree on all of it, bit for bit.
	pub fn state_hash(&self) -> u64 {
		let mut query =
			self.runner.world.query::<(Entity, &Position, Option<&Facing>, Option<&Mind>)>();
		let mut entities: Vec<_> = query.iter().collect();
		entities.sort_by_key(|(entity, ..)| entity.to_bits());
		let mut hash = FNV_OFFSET;
		for (entity, position, facing, mind) in entities {
			let minds = mind.map(|m| (m.goal, m.phase, &m.route, m.pending));
			let line = format!("{:?} {position:?} {facing:?} {minds:?};", entity.to_bits());
			hash = fold_bytes(hash, line.as_bytes());
		}
		fold_bytes(hash, &self.sounds_waiting().to_le_bytes())
	}

	/// How many zombies there are.
	pub fn zombie_count(&self) -> usize {
		let mut zombies = self.runner.world.query::<&ZombieStats>();
		zombies.iter().count()
	}

	/// Where a zombie or character stands.
	pub fn position(
		&self,
		who: Entity,
	) -> Result<Position, ComponentError> {
		Ok(*self.runner.world.get::<&Position>(who)?)
	}

	/// What a zombie is like.
	pub fn zombie_stats(
		&self,
		zombie: Entity,
	) -> Result<ZombieStats, ComponentError> {
		Ok(*self.runner.world.get::<&ZombieStats>(zombie)?)
	}

	/// A copy of what a zombie is doing: its goal, phase and route.
	pub fn zombie_mind(
		&self,
		zombie: Entity,
	) -> Result<Mind, ComponentError> {
		Ok((*self.runner.world.get::<&Mind>(zombie)?).clone())
	}

	/// The name the game gives to what the zombie is doing now.
	pub fn zombie_state(
		&self,
		zombie: Entity,
	) -> Result<ZombieState, ComponentError> {
		let mind = self.runner.world.get::<&Mind>(zombie)?;
		let tunables = self.runner.resources.read::<ZombieTunables>().expect("tunables");
		let pathfind_s = tunables.follow.no_route_pathfind_s;
		let pathfind_ticks = Tick::from_seconds(pathfind_s, self.rate).map_or(0, |t| t.0);
		Ok(mind.state(self.tick(), pathfind_ticks))
	}
}

/// One step of the population applied straight to a `hecs` world, between ticks: the zombies outside `loaded_now` are read, the rules
/// run, and the zombies they remove and make are despawned and spawned at once. The systems of the plugin do the same in the World
/// stage; this form is for the population probe, which replays runs on a map it also edits.
pub fn update_population_directly(
	world: &mut pz_entities::hecs::World,
	system: &mut PopulationSystem,
	env: &PopulationEnv<'_>,
	(now_hours, loaded_now): (f64, &BTreeSet<ChunkPos>),
) -> PopulationReport {
	let mut outside = Vec::new();
	for (entity, position, look) in world
		.query_mut::<With<(Entity, &Position, Option<&ZombieLook>), &ZombieStats>>()
		.into_iter()
	{
		if !loaded_now.contains(&chunk_of_position(position)) {
			outside.push(snapshot_of(entity, (position, look), env.world));
		}
	}
	let changes = system.update(&outside, env, now_hours, loaded_now);
	for entity in changes.despawn {
		let _ = world.despawn(entity);
	}
	for zombie in changes.spawn {
		world.spawn(zombie.into_components());
	}
	changes.report
}

/// The start value of the 64-bit FNV-1a hash.
const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
/// The prime of the 64-bit FNV-1a hash.
const FNV_PRIME: u64 = 0x0100_0000_01b3;

fn fold_bytes(
	mut hash: u64,
	bytes: &[u8],
) -> u64 {
	for byte in bytes {
		hash = (hash ^ u64::from(*byte)).wrapping_mul(FNV_PRIME);
	}
	hash
}
