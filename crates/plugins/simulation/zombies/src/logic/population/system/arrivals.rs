//! Zombies that come in at the border of the loaded area: console events and called hordes (spec `sim/zombie-population.md` P10,
//! P22).
//!
//! The oracle showed the result, not the cause (`sim.pop.border.001`), and the result is what is modelled. A gunshot or an alarm
//! brings a few zombies that stand in the north row of the loaded area some seconds later; the helicopter alone brings none. A horde
//! called from a far point to a near one comes in whole at the border on the line, and stands there.

use pz_actors::placement::Position;
use pz_core::WorldRng;
use pz_world::view::ChunkPos;
use pz_world::zombie_map::CHUNK_SQUARES;

use super::{Changes, PopulationState, StepContext};
use crate::logic::population::look::ZombieLook;
use crate::logic::population::spawn::{Made, make_zombie, middle_of};
use crate::logic::population::streams::{Stream, stream};
use crate::logic::population::system::Rules;

/// The commands of the server console that stand for a world event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConsoleEvent {
	/// A helicopter event on a player: no zombie comes (3 of 3).
	Chopper,
	/// A gunshot on a player.
	Gunshot,
	/// A building alarm.
	Alarm,
}

/// Arrivals that are due later.
#[derive(Debug, Clone, PartialEq)]
pub(in crate::logic::population) enum Pending {
	/// `count` zombies in the north row of the loaded area.
	BorderRow {
		due: f64,
		count: u32,
		serial: u64,
	},
	/// `count` zombies at the border on the line.
	Horde {
		due: f64,
		count: u32,
		line: ((f64, f64), (f64, f64)),
		serial: u64,
	},
}

impl Pending {
	fn due(&self) -> f64 {
		match self {
			Pending::BorderRow {
				due,
				..
			}
			| Pending::Horde {
				due,
				..
			} => *due,
		}
	}
}

/// The edge of the loaded area a horde comes in at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Edge {
	West,
	East,
	North,
	South,
	/// The call started inside the area.
	Inside,
}

impl PopulationState {
	/// P22: a gunshot or an alarm brings zombies to the north row after a delay; a helicopter brings none.
	pub(super) fn schedule_console_event(
		&mut self,
		seed: u64,
		rules: &Rules,
		event: ConsoleEvent,
		now_hours: f64,
	) {
		if event == ConsoleEvent::Chopper {
			return;
		}
		self.serial += 1;
		let tunables = &rules.tunables.events;
		let mut rng = stream(seed, Stream::Events, self.serial, 0);
		let count = draw_between(tunables.arrivals_low, tunables.arrivals_high, &mut rng);
		let delay = draw_delay(tunables.arrival_delay_hours, &mut rng);
		self.pending.push(Pending::BorderRow {
			due: now_hours + delay,
			count,
			serial: self.serial,
		});
	}

	/// P10: a horde of exactly `count` zombies, coming in some seconds later.
	pub(super) fn schedule_horde(
		&mut self,
		seed: u64,
		rules: &Rules,
		count: u32,
		line: ((f64, f64), (f64, f64)),
		now_hours: f64,
	) {
		self.serial += 1;
		let mut rng = stream(seed, Stream::Events, self.serial, 0);
		let delay = draw_delay(rules.tunables.events.horde_delay_hours, &mut rng);
		self.pending.push(Pending::Horde {
			due: now_hours + delay,
			count,
			line,
			serial: self.serial,
		});
	}

	/// Makes the arrivals that are due. An arrival with nothing loaded is lost.
	pub(super) fn run_due_arrivals(
		&mut self,
		ctx: &StepContext<'_>,
		changes: &mut Changes,
	) {
		let (due, later): (Vec<Pending>, Vec<Pending>) = std::mem::take(&mut self.pending)
			.into_iter()
			.partition(|pending| pending.due() <= ctx.now_hours);
		self.pending = later;
		if ctx.rules.options.zombies_are_off() || ctx.loaded_now.is_empty() {
			return;
		}
		for pending in due {
			let (serial, arrived) = match pending {
				Pending::BorderRow {
					count,
					serial,
					..
				} => (serial, ArrivalKind::NorthRow(count)),
				Pending::Horde {
					count,
					line,
					serial,
					..
				} => (serial, ArrivalKind::Horde(count, line)),
			};
			let mut rng = stream(ctx.seed, Stream::Events, serial, 1);
			let arrived = match arrived {
				ArrivalKind::NorthRow(count) => north_row_arrivals(ctx, count, &mut rng),
				ArrivalKind::Horde(count, line) => horde_arrivals(ctx, count, line, &mut rng),
			};
			changes.report.arrived += arrived.len();
			for made in arrived {
				changes.spawn.push(make_zombie(ctx.env, ctx.rules, made, &mut rng));
			}
		}
	}
}

/// What a due arrival is.
enum ArrivalKind {
	NorthRow(u32),
	Horde(u32, ((f64, f64), (f64, f64))),
}

fn draw_between(
	low: u32,
	high: u32,
	rng: &mut WorldRng,
) -> u32 {
	low + rng.below(u64::from(high.saturating_sub(low)) + 1) as u32
}

fn draw_delay(
	(low, high): (f64, f64),
	rng: &mut WorldRng,
) -> f64 {
	low + (high - low) * rng.unit_f64()
}

/// P22: `count` zombies on open squares of the chunks of the north row of the loaded area.
fn north_row_arrivals(
	ctx: &StepContext<'_>,
	count: u32,
	rng: &mut WorldRng,
) -> Vec<Made> {
	let Some(north) = ctx.loaded_now.iter().map(|chunk| chunk.1).min() else {
		return Vec::new();
	};
	let row: Vec<ChunkPos> =
		ctx.loaded_now.iter().copied().filter(|chunk| chunk.1 == north).collect();
	(0..count)
		.map(|_| {
			let chunk = row[rng.below(row.len() as u64) as usize];
			let square = ctx.ground.pick_open_square(chunk, rng);
			standing_at(middle_of(square), ctx, rng)
		})
		.collect()
}

/// P10: the horde stands at the border of the loaded area where the line from the far point to the near point crosses it, a little
/// inside, spread along the border.
fn horde_arrivals(
	ctx: &StepContext<'_>,
	count: u32,
	(from, to): ((f64, f64), (f64, f64)),
	rng: &mut WorldRng,
) -> Vec<Made> {
	let Some(bounds) = loaded_bounds(ctx) else {
		return Vec::new();
	};
	let (entry, edge) = entry_point(bounds, from, to);
	let tunables = &ctx.rules.tunables.events;
	(0..count)
		.map(|_| {
			let along = (rng.unit_f64() * 2.0 - 1.0) * tunables.horde_spread;
			let (x, y) = inset_and_spread(entry, edge, tunables.horde_inset, along);
			let position = Position {
				x,
				y,
				level: 0,
			};
			standing_at(position, ctx, rng)
		})
		.collect()
}

fn standing_at(
	position: Position,
	ctx: &StepContext<'_>,
	rng: &mut WorldRng,
) -> Made {
	let female = rng.chance(ctx.rules.tunables.female_share);
	Made {
		position,
		look: ZombieLook {
			outfit: ctx.rules.mix.outdoor(female, rng),
			female,
		},
		sitting: false,
	}
}

/// The loaded chunks' bounding box in squares: (west, north, east, south), the east and south edges excluded.
fn loaded_bounds(ctx: &StepContext<'_>) -> Option<(f64, f64, f64, f64)> {
	let side = f64::from(CHUNK_SQUARES);
	let west = ctx.loaded_now.iter().map(|chunk| chunk.0).min()?;
	let east = ctx.loaded_now.iter().map(|chunk| chunk.0).max()?;
	let north = ctx.loaded_now.iter().map(|chunk| chunk.1).min()?;
	let south = ctx.loaded_now.iter().map(|chunk| chunk.1).max()?;
	Some((
		f64::from(west) * side,
		f64::from(north) * side,
		f64::from(east + 1) * side,
		f64::from(south + 1) * side,
	))
}

/// Where the segment from `from` to `to` first reaches the box, and through which edge. A start inside the box is its own entry.
fn entry_point(
	(west, north, east, south): (f64, f64, f64, f64),
	from: (f64, f64),
	to: (f64, f64),
) -> ((f64, f64), Edge) {
	if (west..east).contains(&from.0) && (north..south).contains(&from.1) {
		return (from, Edge::Inside);
	}
	let (dx, dy) = (to.0 - from.0, to.1 - from.1);
	let crossing = |edge: Edge| -> Option<(f64, (f64, f64))> {
		let (t, at) = match edge {
			Edge::West => (((west - from.0) / dx), west),
			Edge::East => (((east - from.0) / dx), east),
			Edge::North => (((north - from.1) / dy), north),
			Edge::South => (((south - from.1) / dy), south),
			Edge::Inside => return None,
		};
		if !t.is_finite() || !(0.0..=1.0).contains(&t) {
			return None;
		}
		let point = match edge {
			Edge::West | Edge::East => (at, from.1 + t * dy),
			_ => (from.0 + t * dx, at),
		};
		let on_edge = (west..=east).contains(&point.0) && (north..=south).contains(&point.1);
		on_edge.then_some((t, point))
	};
	[Edge::West, Edge::East, Edge::North, Edge::South]
		.into_iter()
		.filter_map(|edge| crossing(edge).map(|(t, point)| (t, point, edge)))
		.min_by(|a, b| a.0.total_cmp(&b.0))
		.map_or(
			((to.0.clamp(west, east), to.1.clamp(north, south)), Edge::Inside),
			|(_, point, edge)| (point, edge),
		)
}

/// Moves an entry point `inset` squares into the area and `along` squares along the edge.
fn inset_and_spread(
	entry: (f64, f64),
	edge: Edge,
	inset: f64,
	along: f64,
) -> (f64, f64) {
	match edge {
		Edge::West => (entry.0 + inset, entry.1 + along),
		Edge::East => (entry.0 - inset, entry.1 + along),
		Edge::North => (entry.0 + along, entry.1 + inset),
		Edge::South => (entry.0 + along, entry.1 - inset),
		Edge::Inside => (entry.0 + along, entry.1),
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	const BOX: (f64, f64, f64, f64) = (10560.0, 9344.0, 10752.0, 9472.0);

	#[test]
	fn a_line_from_the_east_enters_at_the_east_edge() {
		let (point, edge) = entry_point(BOX, (10790.0, 9400.0), (10640.0, 9400.0));
		assert_eq!(edge, Edge::East);
		assert_eq!(point, (10752.0, 9400.0));
	}

	#[test]
	fn a_call_that_starts_inside_enters_where_it_starts() {
		let (point, edge) = entry_point(BOX, (10600.0, 9400.0), (10640.0, 9400.0));
		assert_eq!((point, edge), ((10600.0, 9400.0), Edge::Inside));
	}

	#[test]
	fn the_stand_is_inside_the_edge_and_spread_along_it() {
		assert_eq!(inset_and_spread((10752.0, 9400.0), Edge::East, 1.1, 0.5), (10750.9, 9400.5));
		assert_eq!(inset_and_spread((10600.0, 9344.0), Edge::North, 1.1, -0.5), (10599.5, 9345.1));
	}
}
