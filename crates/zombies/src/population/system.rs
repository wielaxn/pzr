//! The population: which zombies exist in the loaded area, and the records of those that do not (spec `sim/zombie-population.md`).
//!
//! A chunk gets its zombies when it is first loaded; a chunk that stops being loaded turns its zombies into records, and a chunk
//! loaded again turns its records back into zombies. Areas that were away for long are rearranged, refilled or topped up on their
//! return. Everything is decided on the loaded set the caller gives and the world age in hours, so the system has no clock and no
//! view of players: the simulation turns players into a set of chunks (see [`super::area`]).
//!
//! The shape is three parts, so that the rules can become a scheduled system later without change:
//!
//! - **State**: [`PopulationState`], what the population remembers (records per chunk, the loaded set, the cells' spreads, the
//!   arrivals that are due later). Plain data; nothing else keeps state.
//! - **Rules**: [`PopulationState::step`] and the functions under `system/` and `super::amount`, `super::indoor`, `super::ground`,
//!   `super::outfits`. They read a [`StepContext`] and a snapshot of the world's zombies, change only the state, and return
//!   [`Changes`] (zombies to make, zombies to remove). They write to no entity store and to no world.
//! - **Wrapper**: [`PopulationSystem::update`] reads the zombies outside the loaded set, calls the rules and applies the changes to the entities.
//!
//! One step does, in this order:
//!
//! 1. zombies standing outside the loaded set become records, and chunks that left the set remember when ([`PopulationState::virtualise`]);
//! 2. chunks that enter the set for the first time are populated ([`load`]);
//! 3. chunks that enter again are rearranged and refilled by what their absence calls for ([`absence`]), then their records become
//!    zombies ([`load`]);
//! 4. arrivals that are due (console events, called hordes) stand at the border ([`arrivals`]).

use std::collections::{BTreeMap, BTreeSet};

use pz_actors::placement::Position;
use pz_entities::{Entities, Entity, EntityId, With};
use pz_world::WorldView;
use pz_world::view::{CellPos, ChunkPos, SquarePos};
use pz_world::zombie_map::{CHUNK_SQUARES, ZombieIntensity, cell_of_chunk};

use super::ground::Ground;
use super::indoor::BuildingIndex;
use super::look::{Outfit, ZombieLook, ZombieRecord};
use super::options::PopulationOptions;
use super::outfits::OutfitMix;
use super::spawn::NewZombie;
use super::tunables::PopulationTunables;
use crate::stats::{ZombieLore, ZombieStats};
use crate::system::ZombieSystem;

mod absence;
mod arrivals;
mod load;

pub use arrivals::ConsoleEvent;

/// What the population reads of the rest of the world.
pub struct PopulationEnv<'a> {
	/// The squares, rooms and buildings.
	pub world: &'a dyn WorldView,
	/// The stored zombie intensity of chunks.
	pub intensity: &'a dyn ZombieIntensity,
	/// The zombie rules that make a new zombie's stats.
	pub zombies: &'a ZombieSystem,
	/// The `ZombieLore` options a new zombie's stats are drawn from.
	pub lore: &'a ZombieLore,
}

/// The rules with their numbers.
#[derive(Debug, Clone)]
pub struct Rules {
	/// The sandbox options.
	pub options: PopulationOptions,
	/// The measured numbers.
	pub tunables: PopulationTunables,
	/// The outfit shares.
	pub mix: OutfitMix,
}

/// What one update did, for tests and probes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PopulationReport {
	/// Outdoor zombies made for chunks loaded for the first time.
	pub made_outdoor: usize,
	/// Room zombies made (first loads and reloads).
	pub made_indoor: usize,
	/// Zombies made real from records.
	pub restored: usize,
	/// Zombies turned into records.
	pub recorded: usize,
	/// Outdoor records moved by the rearrangement of an area that was away.
	pub rearranged: usize,
	/// Records added to areas that were away (refill and respawn).
	pub refilled: usize,
	/// Zombies that arrived at the border (events and hordes).
	pub arrived: usize,
}

/// What a step asks the wrapper to do to the entities, and what it did.
#[derive(Debug, Default)]
pub struct Changes {
	/// Zombies to remove (they became records).
	pub despawn: Vec<EntityId>,
	/// Zombies to make.
	pub spawn: Vec<NewZombie>,
	/// The counts.
	pub report: PopulationReport,
}

/// A zombie standing outside the loaded set, as the rules see it.
#[derive(Debug, Clone)]
pub struct ZombieSnapshot {
	/// Its entity.
	pub id: EntityId,
	/// What would be kept of it if its area were left.
	pub record: ZombieRecord,
}

/// Everything one step reads, besides the state and the zombies.
pub struct StepContext<'a> {
	/// The world seed that the random streams come from.
	pub seed: u64,
	/// The rules.
	pub rules: &'a Rules,
	/// The rest of the world.
	pub env: &'a PopulationEnv<'a>,
	/// The world age in hours.
	pub now_hours: f64,
	/// The chunks loaded now.
	pub loaded_now: &'a BTreeSet<ChunkPos>,
	/// The ground of the world.
	pub ground: Ground<'a>,
}

/// What the population remembers of one chunk.
#[derive(Debug, Default)]
pub(super) struct ChunkMemory {
	/// Whether the chunk was populated by a first load.
	pub created: bool,
	/// The world age in hours at which the chunk stopped being loaded; `None` while it is loaded or never was.
	pub left_at: Option<f64>,
	/// Zombies that are only records now.
	pub records: Vec<ZombieRecord>,
	/// How many times the chunk has been loaded again; keys the random stream of each load.
	pub reloads: u64,
}

/// Everything the population remembers.
#[derive(Debug, Default)]
pub struct PopulationState {
	pub(super) memory: BTreeMap<ChunkPos, ChunkMemory>,
	pub(super) loaded: BTreeSet<ChunkPos>,
	pub(super) cell_factors: BTreeMap<CellPos, f64>,
	pub(super) home_cells: BTreeSet<CellPos>,
	pub(super) buildings: Option<BuildingIndex>,
	pub(super) pending: Vec<arrivals::Pending>,
	pub(super) serial: u64,
	started: bool,
}

impl PopulationState {
	/// How many records wait in unloaded chunks.
	pub fn record_count(&self) -> usize {
		self.memory.values().map(|chunk| chunk.records.len()).sum()
	}

	/// The chunks that are loaded now.
	pub fn loaded_chunks(&self) -> &BTreeSet<ChunkPos> {
		&self.loaded
	}

	/// The rules of one step: from the zombies standing outside the set that is loaded now, what to remove and what to make.
	pub fn step(&mut self, ctx: &StepContext<'_>, outside: &[ZombieSnapshot]) -> Changes {
		let mut changes = Changes::default();
		self.remember_home_cells(ctx.loaded_now);
		self.virtualise(ctx, outside, &mut changes);
		let entering: Vec<ChunkPos> = ctx.loaded_now.difference(&self.loaded).copied().collect();
		let (fresh, returning): (Vec<ChunkPos>, Vec<ChunkPos>) = entering
			.into_iter()
			.partition(|chunk| !self.memory.get(chunk).is_some_and(|memory| memory.created));
		if self.loaded != *ctx.loaded_now {
			self.loaded = ctx.loaded_now.clone();
		}
		for chunk in fresh {
			self.first_load(ctx, chunk, &mut changes);
		}
		let area_had_zombies = self.any_records(&returning);
		let mut occupied = self.occupied_squares(&returning);
		self.apply_absences(ctx, &returning, &mut changes);
		for chunk in returning {
			self.restore(ctx, chunk, (area_had_zombies, &mut occupied), &mut changes);
		}
		self.run_due_arrivals(ctx, &mut changes);
		changes
	}

	/// Whether any of these chunks holds a record.
	fn any_records(&self, chunks: &[ChunkPos]) -> bool {
		chunks.iter().any(|chunk| {
			self.memory
				.get(chunk)
				.is_some_and(|memory| !memory.records.is_empty())
		})
	}

	/// The squares that the records of these chunks stand on, so that a zombie that sits down does not take another's square.
	fn occupied_squares(&self, chunks: &[ChunkPos]) -> BTreeSet<(i32, i32)> {
		chunks
			.iter()
			.filter_map(|chunk| self.memory.get(chunk))
			.flat_map(|memory| memory.records.iter())
			.map(|record| {
				let (x, y, _) = record.position.square();
				(x, y)
			})
			.collect()
	}

	/// The cells the first loaded area touches are the home cells, where redistribution does not rearrange (P16).
	fn remember_home_cells(&mut self, loaded_now: &BTreeSet<ChunkPos>) {
		if self.started || loaded_now.is_empty() {
			return;
		}
		self.started = true;
		self.home_cells = loaded_now.iter().map(|&chunk| cell_of(chunk)).collect();
	}

	/// P8: zombies standing in chunks that are not loaded become records; chunks that left the set remember when.
	fn virtualise(
		&mut self,
		ctx: &StepContext<'_>,
		outside: &[ZombieSnapshot],
		changes: &mut Changes,
	) {
		for &chunk in self.loaded.difference(ctx.loaded_now) {
			self.memory.entry(chunk).or_default().left_at = Some(ctx.now_hours);
		}
		for zombie in outside {
			let chunk = chunk_of_position(&zombie.record.position);
			self.memory
				.entry(chunk)
				.or_default()
				.records
				.push(zombie.record.clone());
			changes.despawn.push(zombie.id);
			changes.report.recorded += 1;
		}
	}

	/// The building index, made on first use.
	pub(super) fn building_index(&mut self, world: &dyn WorldView) -> &BuildingIndex {
		self.buildings
			.get_or_insert_with(|| BuildingIndex::build(world))
	}
}

/// The population of one world: the rules, the state and the thin wrapper that reads and writes the entities.
pub struct PopulationSystem {
	seed: u64,
	rules: Rules,
	state: PopulationState,
}

impl PopulationSystem {
	/// A population for a world with this seed.
	pub fn new(
		seed: u64,
		options: PopulationOptions,
		tunables: PopulationTunables,
	) -> PopulationSystem {
		PopulationSystem {
			seed,
			rules: Rules {
				options,
				tunables,
				mix: OutfitMix::default(),
			},
			state: PopulationState::default(),
		}
	}

	/// The options in use.
	pub fn options(&self) -> &PopulationOptions {
		&self.rules.options
	}

	/// The numbers in use.
	pub fn tunables(&self) -> &PopulationTunables {
		&self.rules.tunables
	}

	/// What the population remembers.
	pub fn state(&self) -> &PopulationState {
		&self.state
	}

	/// Brings the zombies of the world in line with the loaded set at world age `now_hours`: reads the zombies, runs the rules and applies
	/// what they ask for.
	pub fn update(
		&mut self,
		entities: &mut Entities,
		env: &PopulationEnv<'_>,
		now_hours: f64,
		loaded_now: &BTreeSet<ChunkPos>,
	) -> PopulationReport {
		let zombies = read_zombies_outside(entities, env.world, loaded_now);
		let ctx = StepContext {
			seed: self.seed,
			rules: &self.rules,
			env,
			now_hours,
			loaded_now,
			ground: Ground::new(env.world),
		};
		let changes = self.state.step(&ctx, &zombies);
		apply(entities, changes)
	}

	/// Schedules the arrivals a console event brings (P22).
	pub fn console_event(&mut self, event: ConsoleEvent, now_hours: f64) {
		self.state
			.schedule_console_event(self.seed, &self.rules, event, now_hours);
	}

	/// Schedules a called horde (P10): `count` zombies come in at the border of the loaded area on the line from `from` to `to`.
	pub fn call_horde(&mut self, count: u32, line: ((f64, f64), (f64, f64)), now_hours: f64) {
		self.state
			.schedule_horde(self.seed, &self.rules, count, line, now_hours);
	}
}

/// The wrapper's reading: the zombies standing outside the loaded set, with what would be kept of each. The rules need no others.
fn read_zombies_outside(
	entities: &Entities,
	world: &dyn WorldView,
	loaded_now: &BTreeSet<ChunkPos>,
) -> Vec<ZombieSnapshot> {
	let mut query =
		entities.query::<With<(Entity, &Position, Option<&ZombieLook>), &ZombieStats>>();
	query
		.iter()
		.filter(|(_, position, _)| !loaded_now.contains(&chunk_of_position(position)))
		.map(|(id, position, look)| {
			let (x, y, level) = position.square();
			ZombieSnapshot {
				id,
				record: ZombieRecord {
					position: *position,
					look: look.cloned().unwrap_or_else(unknown_look),
					indoor: world.room_at(SquarePos::new(x, y, level)).is_some(),
				},
			}
		})
		.collect()
}

/// The wrapper's writing: removes and makes what the rules asked for.
fn apply(entities: &mut Entities, changes: Changes) -> PopulationReport {
	for id in changes.despawn {
		let _ = entities.despawn(id);
	}
	for zombie in changes.spawn {
		zombie.spawn(entities);
	}
	changes.report
}

/// The cell a chunk is in.
pub(super) fn cell_of(chunk: ChunkPos) -> CellPos {
	(cell_of_chunk(chunk.0), cell_of_chunk(chunk.1))
}

/// The chunk a position is in.
pub(super) fn chunk_of_position(position: &Position) -> ChunkPos {
	let (x, y, _) = position.square();
	(x.div_euclid(CHUNK_SQUARES), y.div_euclid(CHUNK_SQUARES))
}

/// A zombie that no population made has no outfit on record.
fn unknown_look() -> ZombieLook {
	ZombieLook {
		outfit: Outfit(String::new()),
		female: false,
	}
}
