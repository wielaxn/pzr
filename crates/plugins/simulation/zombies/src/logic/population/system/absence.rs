//! What an area that was away comes back to (spec `sim/zombie-population.md` P15 to P18).
//!
//! Three things can have happened to the records of an area while nobody saw it, each decided when the area is loaded again:
//!
//! - **Rearrangement** (P16): with redistribution on and the area away for at least `RedistributeHours`, most of its outdoor zombies
//!   stand somewhere else in the area, and about half of those in chunks of intensity 0. Not in the cell the world started in
//!   (the town kept 61 of 67 and 51 of 57; **why is open**, `sim.pop.redistribute.001`).
//! - **Refill** (P17): an area that holds far fewer zombies than its first load would give (an emptied one) gets some back, in the
//!   north row of the loaded area and spread over its chunks, when redistribution is on and the absence is long enough.
//! - **Respawn** (P18): the same refill, by the respawn options: intervals of `RespawnHours` completed after the unseen hours, each
//!   returning a share of what is missing, scaled by the multiplier.
//!
//! A removed or killed zombie leaves no record, so with both off an emptied area stays empty (P15).

use std::collections::BTreeMap;

use pz_core::WorldRng;
use pz_world::view::{CellPos, ChunkPos};

use super::{Changes, PopulationState, StepContext};
use crate::logic::population::amount::{expected_in_chunk, group_chance, group_factor};
use crate::logic::population::ground::Ground;
use crate::logic::population::look::{ZombieLook, ZombieRecord};
use crate::logic::population::options::PopulationOptions;
use crate::logic::population::outfits::OutfitMix;
use crate::logic::population::spawn::middle_of;
use crate::logic::population::streams::{Stream, chunk_key, stream};
use crate::logic::population::system::cell_of;
use crate::logic::population::tunables::PopulationTunables;

const HOURS_PER_DAY: f64 = 24.0;

/// The chunks of one cell that are loaded again together, and how long they were away.
struct ReturningArea {
	cell: CellPos,
	chunks: Vec<ChunkPos>,
	hours_away: f64,
}

impl PopulationState {
	/// Applies rearrangement, refill and respawn to the records of the chunks that enter the loaded set again.
	pub(super) fn apply_absences(
		&mut self,
		ctx: &StepContext<'_>,
		returning: &[ChunkPos],
		changes: &mut Changes,
	) {
		if ctx.rules.options.zombies_are_off() {
			return;
		}
		for area in self.returning_areas(ctx.now_hours, returning) {
			self.serial += 1;
			let mut rng =
				stream(ctx.seed, Stream::Rearrange, chunk_key(area.chunks[0]), self.serial);
			let mut pool = self.take_records(&area);
			if self.is_rearranged(ctx, &area) {
				changes.report.rearranged += rearrange(&mut pool, &area.chunks, ctx, &mut rng);
			}
			let share = refill_share(&ctx.rules.options, &ctx.rules.tunables, area.hours_away);
			let missing = self.missing_outdoor(ctx, &area, &pool);
			let wanted = binomial(missing.round() as u32, share, &mut rng);
			let arrivals = new_arrivals(wanted, &area.chunks, ctx, &mut rng);
			changes.report.refilled += arrivals.len();
			pool.extend(arrivals);
			self.put_records(pool);
		}
	}

	fn returning_areas(
		&self,
		now_hours: f64,
		returning: &[ChunkPos],
	) -> Vec<ReturningArea> {
		let mut by_cell: BTreeMap<CellPos, Vec<ChunkPos>> = BTreeMap::new();
		for &chunk in returning {
			by_cell.entry(cell_of(chunk)).or_default().push(chunk);
		}
		by_cell
			.into_iter()
			.map(|(cell, chunks)| {
				let hours_away = chunks
					.iter()
					.filter_map(|chunk| self.memory.get(chunk).and_then(|memory| memory.left_at))
					.map(|left_at| now_hours - left_at)
					.fold(f64::INFINITY, f64::min);
				ReturningArea {
					cell,
					chunks,
					hours_away: if hours_away.is_finite() {
						hours_away
					} else {
						0.0
					},
				}
			})
			.collect()
	}

	fn take_records(
		&mut self,
		area: &ReturningArea,
	) -> Vec<(ChunkPos, ZombieRecord)> {
		let mut pool = Vec::new();
		for &chunk in &area.chunks {
			if let Some(memory) = self.memory.get_mut(&chunk) {
				pool.extend(
					std::mem::take(&mut memory.records).into_iter().map(|record| (chunk, record)),
				);
			}
		}
		pool
	}

	fn put_records(
		&mut self,
		pool: Vec<(ChunkPos, ZombieRecord)>,
	) {
		for (chunk, record) in pool {
			self.memory.entry(chunk).or_default().records.push(record);
		}
	}

	/// P16: redistribution is on, the area was away long enough, and it is not in a home cell.
	fn is_rearranged(
		&self,
		ctx: &StepContext<'_>,
		area: &ReturningArea,
	) -> bool {
		let options = &ctx.rules.options;
		options.redistribution_is_on()
			&& area.hours_away >= options.redistribute_hours
			&& !self.home_cells.contains(&area.cell)
	}

	/// P17: how many outdoor zombies the area lacks against its first load, when it holds under the refill threshold; else 0.
	fn missing_outdoor(
		&mut self,
		ctx: &StepContext<'_>,
		area: &ReturningArea,
		pool: &[(ChunkPos, ZombieRecord)],
	) -> f64 {
		let options = &ctx.rules.options;
		let tunables = &ctx.rules.tunables;
		let factor = group_factor(options, tunables, ctx.now_hours / HOURS_PER_DAY);
		let spread = self.cell_spread(ctx, area.cell);
		let expected: f64 = area
			.chunks
			.iter()
			.map(|&chunk| {
				let chance =
					group_chance(options, tunables, ctx.env.intensity.zombie_intensity(chunk));
				expected_in_chunk(chance, factor, spread)
			})
			.sum();
		let present = pool.iter().filter(|(_, record)| !record.indoor).count() as f64;
		if present < tunables.redistribution.refill_below_share * expected {
			expected - present
		} else {
			0.0
		}
	}
}

/// P18: the share of the missing zombies that respawn returns: the step share times the intervals completed times the multiplier,
/// at most all of them. Linear in the multiplier, as measured (10 against 36 for 0.3).
pub fn respawn_share(
	options: &PopulationOptions,
	tunables: &PopulationTunables,
	hours_away: f64,
) -> f64 {
	if !options.respawn_is_on() || hours_away < options.respawn_unseen_hours {
		return 0.0;
	}
	let intervals = ((hours_away - options.respawn_unseen_hours) / options.respawn_hours).floor();
	if intervals < 1.0 {
		return 0.0;
	}
	(tunables.respawn.step_share * intervals * options.respawn_multiplier).min(1.0)
}

/// P17: the share of the missing zombies that redistribution returns: a fixed share once the area was away for `RedistributeHours`.
pub fn redistribution_share(
	options: &PopulationOptions,
	tunables: &PopulationTunables,
	hours_away: f64,
) -> f64 {
	if options.redistribution_is_on() && hours_away >= options.redistribute_hours {
		tunables.redistribution.refill_share
	} else {
		0.0
	}
}

/// The share of the missing zombies that come back by either rule.
pub fn refill_share(
	options: &PopulationOptions,
	tunables: &PopulationTunables,
	hours_away: f64,
) -> f64 {
	let by_redistribution = redistribution_share(options, tunables, hours_away);
	let by_respawn = respawn_share(options, tunables, hours_away);
	1.0 - (1.0 - by_redistribution) * (1.0 - by_respawn)
}

/// P16: keeps a share of the outdoor records where they are and moves the others to a drawn chunk of the area, either any chunk or one
/// of non-zero intensity. Returns how many moved.
fn rearrange(
	pool: &mut [(ChunkPos, ZombieRecord)],
	chunks: &[ChunkPos],
	ctx: &StepContext<'_>,
	rng: &mut WorldRng,
) -> usize {
	let tunables = &ctx.rules.tunables.redistribution;
	let with_intensity: Vec<ChunkPos> = chunks
		.iter()
		.copied()
		.filter(|&chunk| ctx.env.intensity.zombie_intensity(chunk) > 0)
		.collect();
	let mut moved = 0;
	for (chunk, record) in pool.iter_mut() {
		if record.indoor || rng.chance(tunables.keep_share) {
			continue;
		}
		let anywhere = with_intensity.is_empty() || rng.chance(tunables.uniform_share);
		let candidates = if anywhere {
			chunks
		} else {
			&with_intensity
		};
		*chunk = candidates[rng.below(candidates.len() as u64) as usize];
		record.position = middle_of(ctx.ground.pick_open_square(*chunk, rng));
		moved += 1;
	}
	moved
}

/// P17: records for `count` new zombies, a share in the north row of the loaded area and the rest spread over the chunks.
fn new_arrivals(
	count: u32,
	chunks: &[ChunkPos],
	ctx: &StepContext<'_>,
	rng: &mut WorldRng,
) -> Vec<(ChunkPos, ZombieRecord)> {
	let north = ctx.loaded_now.iter().map(|chunk| chunk.1).min();
	let border: Vec<ChunkPos> =
		chunks.iter().copied().filter(|chunk| Some(chunk.1) == north).collect();
	let tunables = &ctx.rules.tunables;
	(0..count)
		.map(|_| {
			let on_border =
				!border.is_empty() && rng.chance(tunables.redistribution.border_row_share);
			let from = if on_border {
				&border
			} else {
				chunks
			};
			let chunk = from[rng.below(from.len() as u64) as usize];
			let record = new_record(chunk, &ctx.ground, &ctx.rules.mix, tunables.female_share, rng);
			(chunk, record)
		})
		.collect()
}

/// A record of an ordinary outdoor zombie on an open square of the chunk.
pub(super) fn new_record(
	chunk: ChunkPos,
	ground: &Ground<'_>,
	mix: &OutfitMix,
	female_share: f64,
	rng: &mut WorldRng,
) -> ZombieRecord {
	let female = rng.chance(female_share);
	ZombieRecord {
		position: middle_of(ground.pick_open_square(chunk, rng)),
		look: ZombieLook {
			outfit: mix.outdoor(female, rng),
			female,
		},
		indoor: false,
	}
}

fn binomial(
	trials: u32,
	chance: f64,
	rng: &mut WorldRng,
) -> u32 {
	(0..trials).filter(|_| rng.chance(chance)).count() as u32
}

#[cfg(test)]
mod tests {
	use super::*;

	fn respawning(
		hours: f64,
		unseen: f64,
		multiplier: f64,
	) -> PopulationOptions {
		PopulationOptions {
			respawn_hours: hours,
			respawn_unseen_hours: unseen,
			respawn_multiplier: multiplier,
			..PopulationOptions::default()
		}
	}

	#[test]
	fn respawn_needs_the_unseen_hours_and_scales_with_the_multiplier() {
		let tunables = PopulationTunables::default();
		// P18: 49 hours away. Nothing when the unseen requirement is 60 hours; less with a smaller multiplier; less with a longer interval.
		let full = respawn_share(&respawning(12.0, 6.0, 1.0), &tunables, 49.0);
		let small = respawn_share(&respawning(12.0, 6.0, 0.3), &tunables, 49.0);
		let long = respawn_share(&respawning(24.0, 6.0, 1.0), &tunables, 49.0);
		assert_eq!(respawn_share(&respawning(12.0, 60.0, 1.0), &tunables, 49.0), 0.0);
		assert!(0.15 < small / full && small / full < 0.45, "{small} {full}");
		assert!(long < full);
		assert_eq!(respawn_share(&PopulationOptions::default(), &tunables, 49.0), 0.0);
	}

	#[test]
	fn redistribution_refills_only_after_its_hours_and_only_when_on() {
		let tunables = PopulationTunables::default();
		let stock = PopulationOptions::default();
		assert!(redistribution_share(&stock, &tunables, 49.0) > 0.0);
		assert_eq!(redistribution_share(&stock, &tunables, 6.0), 0.0);
		let off = PopulationOptions {
			redistribute_hours: 0.0,
			..stock
		};
		assert_eq!(redistribution_share(&off, &tunables, 49.0), 0.0);
	}
}
