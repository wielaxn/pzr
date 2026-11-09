//! A hash of everything the simulation plugins keep: every entity with the components the plugins define, in entity order, and the
//! resources that change while the game runs. Two runs give the same hash exactly when they agree on all of it, bit for bit.

use std::fmt::{Debug, Write};

use pz_actors::PlayerKind;
use pz_actors::ecs::components::character::{CarryState, Inventory, Surroundings};
use pz_actors::ecs::components::skills::Skills;
use pz_actors::logic::body_parts::Injuries;
use pz_actors::logic::moodles::Moodles;
use pz_actors::logic::movement::Movement;
use pz_actors::logic::stats::BodyStats;
use pz_actors::placement::{Facing, Position};
use pz_animation::{ActionMachine, AnimationPose, AnimationVariables, Animator, RootMotion};
use pz_audio::{AudioDevice, LocalListener, SoundId};
use pz_climate::WorldClock;
use pz_entities::hecs::{Component, EntityRef};
use pz_entities::{Runner, Time};
use pz_nav::PathService;
use pz_stages::WorldAgeHours;
use pz_time::UpdatePacing;
use pz_vision::SeenMemory;
use pz_vision::ecs::components::player_square::PlayerSquare;
use pz_vision::ecs::components::viewer::Viewer;
use pz_vision::logic::cone::{ConeState, ViewShape};
use pz_vision::logic::field::SightField;
use pz_vision::logic::server::ServerSight;
use pz_world::Terrain;
use pz_world::ecs::components::{CurrentState, WorldObject};
use pz_world::ecs::resources::refused_edits::RefusedEdits;
use pz_zombies::logic::population::ZombieLook;
use pz_zombies::{Mind, NoiseQueue, Population, ZombieStats};

/// The start value of the 64-bit FNV-1a hash.
const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
/// The prime of the 64-bit FNV-1a hash.
const FNV_PRIME: u64 = 0x0100_0000_01b3;
/// How many sound ids the audio backend is asked about: every sound the script starts has one of the first ones.
const SOUND_IDS_ASKED: u64 = 64;

/// A 64-bit FNV-1a hash that text is written into, so a `Debug` form is hashed without being kept.
pub struct Hasher(pub u64);

impl Write for Hasher {
	fn write_str(
		&mut self,
		text: &str,
	) -> std::fmt::Result {
		for byte in text.bytes() {
			self.0 = (self.0 ^ u64::from(byte)).wrapping_mul(FNV_PRIME);
		}
		Ok(())
	}
}

/// The hash of the app kept in parts, one per area of the simulation, so that a test can say which area a change reached.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PartHashes {
	/// The clocks: tick, time, game clock, update pacing and world age.
	pub clocks: u64,
	/// The zombies, the population, the noise queue and the path service they ask.
	pub zombies: u64,
	/// The characters (everything that is not a zombie, a viewer, a server block or a promoted object).
	pub characters: u64,
	/// The viewers, the server blocks and the seen memory.
	pub vision: u64,
	/// The sounds playing on the sound backend.
	pub audio: u64,
	/// The terrain, the promoted objects and the refused edits.
	pub world: u64,
}

impl PartHashes {
	/// The parts of the app as it stands.
	pub fn of(runner: &Runner) -> PartHashes {
		PartHashes {
			clocks: hash_part(|hasher| hash_clocks(hasher, runner)),
			zombies: hash_part(|hasher| {
				hash_entities_of(hasher, runner, Area::Zombies);
				hash_population(hasher, runner);
				hash_noises_and_paths(hasher, runner);
			}),
			characters: hash_part(|hasher| hash_entities_of(hasher, runner, Area::Characters)),
			vision: hash_part(|hasher| {
				hash_entities_of(hasher, runner, Area::Vision);
				let seen = runner.resources.read::<SeenMemory>().expect("seen memory");
				let _ = write!(hasher, "{:?}", *seen);
			}),
			audio: hash_part(|hasher| hash_sounds(hasher, runner)),
			world: hash_part(|hasher| {
				hash_entities_of(hasher, runner, Area::World);
				hash_terrain(hasher, runner);
				let refused = runner.resources.read::<RefusedEdits>().expect("refused edits");
				let _ = write!(hasher, "{:?}", *refused);
			}),
		}
	}

	/// The parts folded into one number.
	pub fn combined(&self) -> u64 {
		let mut hasher = Hasher(FNV_OFFSET);
		let _ = write!(hasher, "{self:?}");
		hasher.0
	}
}

/// The hash of the whole app: its entities, its resources and the tick it has reached.
pub fn hash_of(runner: &Runner) -> u64 {
	PartHashes::of(runner).combined()
}

pub fn hash_part(fill: impl FnOnce(&mut Hasher)) -> u64 {
	let mut hasher = Hasher(FNV_OFFSET);
	fill(&mut hasher);
	hasher.0
}

/// The area of the simulation an entity belongs to, by the components it has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Area {
	Zombies,
	Vision,
	World,
	Characters,
}

impl Area {
	fn of(entity: EntityRef<'_>) -> Area {
		if entity.has::<ZombieStats>() {
			Area::Zombies
		} else if entity.has::<Viewer>() || entity.has::<ServerSight>() {
			Area::Vision
		} else if entity.has::<WorldObject>() {
			Area::World
		} else {
			Area::Characters
		}
	}
}

fn hash_entities_of(
	hasher: &mut Hasher,
	runner: &Runner,
	area: Area,
) {
	let mut entities: Vec<EntityRef<'_>> =
		runner.world.iter().filter(|entity| Area::of(*entity) == area).collect();
	entities.sort_by_key(|entity| entity.entity().to_bits());
	for entity in entities {
		let _ =
			write!(hasher, "#{} {};", entity.entity().to_bits(), entity.component_types().count());
		hash_components(hasher, entity);
	}
}

/// Hashes the components of the plugins that an entity has.
macro_rules! hash_each {
	($hasher:expr, $entity:expr, $($component:ty),+ $(,)?) => {
		$(hash_component::<$component>($hasher, $entity);)+
	};
}

fn hash_components(
	hasher: &mut Hasher,
	entity: EntityRef<'_>,
) {
	hash_each!(
		hasher,
		entity,
		Position,
		Facing,
		PlayerKind,
		Mind,
		ZombieStats,
		ZombieLook,
		BodyStats,
		Moodles,
		Skills,
		CarryState,
		Surroundings,
		Inventory,
		Injuries,
		Movement,
		Viewer,
		ConeState,
		ViewShape,
		SightField,
		PlayerSquare,
		ServerSight,
		LocalListener,
		WorldObject,
		CurrentState,
		ActionMachine,
		Animator,
		AnimationVariables,
		AnimationPose,
		RootMotion,
	);
}

pub fn hash_component<T: Component + Debug>(
	hasher: &mut Hasher,
	entity: EntityRef<'_>,
) {
	if let Some(component) = entity.get::<&T>() {
		let _ = write!(hasher, "{:?};", *component);
	}
}

fn hash_clocks(
	hasher: &mut Hasher,
	runner: &Runner,
) {
	let resources = &runner.resources;
	let _ = write!(hasher, "tick {}", runner.ticks());
	let _ = write!(hasher, "{:?}", *resources.read::<Time>().expect("time"));
	let _ = write!(hasher, "{:?}", *resources.read::<WorldClock>().expect("clock"));
	let _ = write!(hasher, "{:?}", *resources.read::<UpdatePacing>().expect("pacing"));
	let _ = write!(hasher, "{:?}", *resources.read::<WorldAgeHours>().expect("age"));
}

fn hash_noises_and_paths(
	hasher: &mut Hasher,
	runner: &Runner,
) {
	let resources = &runner.resources;
	let _ = write!(hasher, "noises {}", resources.read::<NoiseQueue>().expect("noises").len());
	let _ = write!(hasher, "paths {}", resources.read::<PathService>().expect("paths").in_flight());
}

fn hash_terrain(
	hasher: &mut Hasher,
	runner: &Runner,
) {
	let terrain = runner.resources.read::<Terrain>().expect("terrain");
	let view = terrain.view();
	let _ = write!(hasher, "world {:?} chunks {}", view.revision(), view.loaded_chunks().count());
}

fn hash_population(
	hasher: &mut Hasher,
	runner: &Runner,
) {
	let population = runner.resources.read::<Population>().expect("population");
	let state = population.system.state();
	let _ = write!(hasher, "population {} {:?}", state.record_count(), state.loaded_chunks());
	let _ = write!(hasher, "{:?}", population.last);
}

fn hash_sounds(
	hasher: &mut Hasher,
	runner: &Runner,
) {
	let mut device = runner.resources.write::<AudioDevice>().expect("audio device");
	let playing = device.backend().map(|backend| {
		(1..=SOUND_IDS_ASKED)
			.filter(|&raw| backend.is_playing(SoundId::from_raw(raw)))
			.collect::<Vec<_>>()
	});
	let _ = write!(hasher, "sounds {playing:?}");
}
