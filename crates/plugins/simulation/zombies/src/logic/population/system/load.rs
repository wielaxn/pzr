//! A chunk entering the loaded set: its first population (P1 to P7, P19) and the return of its records (P8, P12 to P14).

use std::collections::BTreeSet;

use pz_actors::placement::Position;
use pz_core::WorldRng;
use pz_world::view::{CellPos, ChunkPos};

use super::{Changes, PopulationState, StepContext};
use crate::logic::population::amount::{cell_factor, draw_group_size, group_chance, group_factor};
use crate::logic::population::indoor::roll_room_groups;
use crate::logic::population::look::{ZombieLook, ZombieRecord};
use crate::logic::population::spawn::{Made, make_zombie, maybe_sit_against_wall, middle_of};
use crate::logic::population::streams::{Stream, chunk_key, stream};
use crate::logic::population::system::cell_of;

const HOURS_PER_DAY: f64 = 24.0;

impl PopulationState {
	/// A chunk loaded for the first time: its outdoor zombies from its intensity and the options, its room zombies, and the records
	/// of zombies that stood on it before it was ever loaded.
	pub(super) fn first_load(
		&mut self,
		ctx: &StepContext<'_>,
		chunk: ChunkPos,
		changes: &mut Changes,
	) {
		let memory = self.memory.entry(chunk).or_default();
		memory.created = true;
		memory.left_at = None;
		let strays = std::mem::take(&mut memory.records);
		if !ctx.rules.options.zombies_are_off() {
			let mut rng = stream(ctx.seed, Stream::FirstLoad, chunk_key(chunk), 0);
			let count = self.outdoor_count(ctx, chunk, &mut rng);
			for _ in 0..count {
				let made = outdoor_zombie(ctx, chunk, &mut rng);
				changes.spawn.push(make_zombie(ctx.env, ctx.rules, made, &mut rng));
			}
			changes.report.made_outdoor += count as usize;
			let chance = ctx.rules.tunables.indoor.first_load_chance;
			self.make_room_groups(ctx, chunk, (chance, 0), changes);
		}
		restore_records(ctx, chunk, strays, (0, &mut BTreeSet::new()), changes);
	}

	/// A chunk loaded again: its records become zombies, and its buildings roll for room groups again (P14b) unless the area it came
	/// back with was empty (P15: an emptied area stayed empty with redistribution and respawn off). `occupied` holds the squares that
	/// records of the area stand on.
	pub(super) fn restore(
		&mut self,
		ctx: &StepContext<'_>,
		chunk: ChunkPos,
		(area_had_zombies, occupied): (bool, &mut BTreeSet<(i32, i32)>),
		changes: &mut Changes,
	) {
		let memory = self.memory.entry(chunk).or_default();
		memory.reloads += 1;
		memory.left_at = None;
		let reloads = memory.reloads;
		let records = std::mem::take(&mut memory.records);
		restore_records(ctx, chunk, records, (reloads, occupied), changes);
		if area_had_zombies && !ctx.rules.options.zombies_are_off() {
			let chance = ctx.rules.tunables.indoor.reload_chance;
			self.make_room_groups(ctx, chunk, (chance, reloads), changes);
		}
	}

	/// P2, P4, P5, P19: how many outdoor zombies a first-loaded chunk gets.
	fn outdoor_count(
		&mut self,
		ctx: &StepContext<'_>,
		chunk: ChunkPos,
		rng: &mut WorldRng,
	) -> u32 {
		let options = &ctx.rules.options;
		let tunables = &ctx.rules.tunables;
		let intensity = ctx.env.intensity.zombie_intensity(chunk);
		let chance = group_chance(options, tunables, intensity);
		let factor = group_factor(options, tunables, ctx.now_hours / HOURS_PER_DAY);
		let spread = self.cell_spread(ctx, cell_of(chunk));
		draw_group_size(chance * spread, factor, rng)
	}

	/// P2: the cell's own factor, drawn once from its own stream.
	pub(super) fn cell_spread(
		&mut self,
		ctx: &StepContext<'_>,
		cell: CellPos,
	) -> f64 {
		let spread = ctx.rules.tunables.cell_spread;
		*self.cell_factors.entry(cell).or_insert_with(|| {
			let key = (u64::from(cell.0 as u32) << 32) | u64::from(cell.1 as u32);
			cell_factor(spread, &mut stream(ctx.seed, Stream::CellSpread, key, 0))
		})
	}

	fn make_room_groups(
		&mut self,
		ctx: &StepContext<'_>,
		chunk: ChunkPos,
		(chance, repeat): (f64, u64),
		changes: &mut Changes,
	) {
		let mut rng = stream(ctx.seed, Stream::Indoor, chunk_key(chunk), repeat);
		let index = self.building_index(ctx.env.world);
		let tunables = &ctx.rules.tunables;
		let made = roll_room_groups(
			ctx.env.world,
			index,
			chunk,
			chance,
			(&tunables.indoor, &ctx.rules.mix),
			&mut rng,
		);
		changes.report.made_indoor += made.len();
		for zombie in made {
			let made = Made {
				position: zombie.position,
				look: zombie.look,
				sitting: false,
			};
			changes.spawn.push(make_zombie(ctx.env, ctx.rules, made, &mut rng));
		}
	}
}

/// One outdoor zombie of a chunk: an open square, a sex and an outfit, and maybe a seat by a wall.
fn outdoor_zombie(
	ctx: &StepContext<'_>,
	chunk: ChunkPos,
	rng: &mut WorldRng,
) -> Made {
	let square = ctx.ground.pick_open_square(chunk, rng);
	let female = rng.chance(ctx.rules.tunables.female_share);
	let outfit = ctx.rules.mix.outdoor(female, rng);
	let (position, sitting) = maybe_sit_against_wall(
		middle_of(square),
		(&ctx.ground, &BTreeSet::new()),
		&ctx.rules.tunables,
		rng,
	);
	Made {
		position,
		look: ZombieLook {
			outfit,
			female,
		},
		sitting,
	}
}

/// P12 to P14: records become zombies on their old place with their outfit and sex; health and stats are drawn again; an outdoor zombie
/// may be seated against a wall nearby.
fn restore_records(
	ctx: &StepContext<'_>,
	chunk: ChunkPos,
	records: Vec<ZombieRecord>,
	(repeat, occupied): (u64, &mut BTreeSet<(i32, i32)>),
	changes: &mut Changes,
) {
	let mut rng = stream(ctx.seed, Stream::Restore, chunk_key(chunk), repeat);
	for record in records {
		let (position, sitting) = if record.indoor {
			(record.position, false)
		} else {
			let seat = maybe_sit_against_wall(
				record.position,
				(&ctx.ground, &*occupied),
				&ctx.rules.tunables,
				&mut rng,
			);
			occupy(occupied, record.position, seat.0);
			seat
		};
		let made = Made {
			position,
			look: record.look,
			sitting,
		};
		changes.spawn.push(make_zombie(ctx.env, ctx.rules, made, &mut rng));
		changes.report.restored += 1;
	}
}

/// A zombie that moved from one square to another frees the first and takes the second.
fn occupy(
	occupied: &mut BTreeSet<(i32, i32)>,
	from: Position,
	to: Position,
) {
	let (from_x, from_y, _) = from.square();
	let (to_x, to_y, _) = to.square();
	occupied.remove(&(from_x, from_y));
	occupied.insert((to_x, to_y));
}
