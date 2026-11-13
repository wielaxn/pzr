//! The line of sight between two squares on one level or on levels next to each other (spec `spec/render/vision.md` V12, V35).
//!
//! The line is walked from the target square towards the viewer's square. Along the longer axis it takes one square per step;
//! the other coordinate is the floor of the line through the squares' centres, in exact arithmetic, and where the line lands
//! exactly on a square corner the lower (north or west) of the two squares is taken. Every step is tested with the edge rules
//! ([`crate::logic::step`]); the target itself must not block.
//!
//! A line between levels runs on the target's level up to a share of its length, then on the levels between, and on the viewer's level at the end;
//! in each square where it changes level it takes a level step (a solid floor stops it, [`level_step_blocked`]). Levels three or more apart are
//! never seen across. A square that does not exist above the ground is open air.
//!
//! This is the modelled rule: the game's own native rule differs from it at the edges of shadows (`render.vision.los.boundary.001`,
//! V13 and V29). Measured agreement of this model with the game's could-see flags: 98.19 percent of 31,478 squares in 36 scenes
//! (V12), 96.45 percent around isolated obstacles (V29). The boundary rule of the game is not derived.

use std::borrow::Cow;

use pz_world::{Level, SquareArea, SquareFlags, SquarePos, WorldView};

use crate::logic::block::{SightBlock, SightSquares};
use crate::logic::objects::SightSquare;
use crate::logic::step::{DiagonalTest, LineResult, StepRules, level_step_blocked};

/// The most levels apart a target and a viewer can be and still see each other.
pub const MOST_LEVELS_APART: usize = 2;

/// Where a line between levels changes level: for each number of levels apart, the shares (numerator, denominator) of the line's length in squares,
/// counted from the target, at which it passes to the next level towards the viewer.
// fitted: the V35 listings (`ca-g1`, `ca-g3`, `ca-g4`; lighting off, the player standing still, doors as the run had them), the viewer on a roof, a mezzanine, a
// stair and the ground, lines up and down alike. One level apart, 3/8: fitted on `ca_up1_S`, `ca_up1_N2`, `ca_m1_z1`, `ca_m2_z1` (3,983 squares, agreement 94.9 percent,
// F1 0.936), the score is flat for shares from 3/10 to 21/50; held out on the levels one apart of the 15 other scenes (7,291 squares, agreement 96.4 percent, F1 0.927). Two levels apart,
// 1/8 then 3/4: fitted on the levels two above the player in the out-of-doors scenes `ca_m1_out_nw`, `_se`, `ca_m2_out_se`, `ca_m5_out`, `ca_ws3_N`, `ca_ww3_E` (agreement
// 95.8 percent), flat for the first share from 0 to 1/4 and the second from 1/2 to 1; there are no other stock squares two levels apart that could be seen (2 in 1,436), so it
// has no hold-out. Three apart: none of the listings' squares is could-see. Replace with a rule when the mechanism is found; a ray from an eye to the middle of the
// target, with the levels changing where it crosses the floor planes, does not give these shares (the best of its grid of eye and target heights: F1 0.925 on the same squares).
const LEVEL_CHANGE_SHARES: [&[(i32, i32)]; MOST_LEVELS_APART] = [&[(3, 8)], &[(1, 8), (3, 4)]];

/// What a line walk is asked for besides the two ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LineOptions {
	/// The Lua call can ignore doors; sight then passes closed doors.
	pub ignore_doors: bool,
	/// The client tests a diagonal step from both squares, the server from one (`spec/sim/vision.md` S3a).
	pub diagonal: DiagonalTest,
}

/// The squares a line visits after its start, in order, ending on the other end.
#[derive(Debug, Clone)]
pub struct LineWalk {
	start: (i32, i32),
	dx: i32,
	dy: i32,
	long_steps: i32,
	step: i32,
}

impl LineWalk {
	/// The walk from `from` to `to` (squares).
	pub fn new(
		from: (i32, i32),
		to: (i32, i32),
	) -> LineWalk {
		let (dx, dy) = (to.0 - from.0, to.1 - from.1);
		LineWalk {
			start: from,
			dx,
			dy,
			long_steps: dx.abs().max(dy.abs()),
			step: 0,
		}
	}

	/// The short coordinate (relative to the start) after `step` steps of the long axis: the floor of the line through the
	/// centres, except that a line landing exactly on a corner takes the lower square (`ceil(t) - 1` at a whole `t`).
	fn short_offset(
		&self,
		short_delta: i32,
	) -> i32 {
		let steps_in_halves = 2 * self.long_steps;
		(self.long_steps + 2 * self.step * short_delta - 1).div_euclid(steps_in_halves)
	}
}

impl Iterator for LineWalk {
	type Item = (i32, i32);

	fn next(&mut self) -> Option<(i32, i32)> {
		if self.step >= self.long_steps {
			return None;
		}
		self.step += 1;
		let square = if self.dx.abs() > self.dy.abs() {
			let x = self.start.0 + self.step * self.dx.signum();
			(x, self.start.1 + self.short_offset(self.dy))
		} else {
			let y = self.start.1 + self.step * self.dy.signum();
			(self.start.0 + self.short_offset(self.dx), y)
		};
		Some(square)
	}
}

/// Walks the line from `from` to `to` on one level and says how it ends. The two ends are equal: clear.
///
/// A square missing from the block lets the line pass at once but the next step then spans two squares and blocks, so a gap
/// in the middle of a line (a chunk not loaded) blocks it, as the reference model does; above the ground a missing square is open air.
pub fn line_between<B: SightSquares + ?Sized>(
	block: &B,
	from: (i32, i32),
	to: (i32, i32),
	level: Level,
	options: LineOptions,
) -> LineResult {
	line_between_levels(
		block,
		SquarePos::new(from.0, from.1, level),
		SquarePos::new(to.0, to.1, level),
		options,
	)
}

/// Walks the line from the `target` square to the `viewer`'s square, on one level or on levels up to two apart, and says how it ends (V35). Levels
/// further apart are blocked. A line between levels needs the target square to exist.
pub fn line_between_levels<B: SightSquares + ?Sized>(
	block: &B,
	target: SquarePos,
	viewer: SquarePos,
	options: LineOptions,
) -> LineResult {
	let levels_apart = (viewer.z - target.z).unsigned_abs() as usize;
	if levels_apart > MOST_LEVELS_APART {
		return LineResult::Blocked;
	}
	let from = (target.x, target.y);
	let to = (viewer.x, viewer.y);
	let length = (to.0 - from.0).abs().max((to.1 - from.1).abs());
	let rules = StepRules::new(block, options.diagonal, options.ignore_doors);
	let mut level = target.z;
	let mut changes_made = 0;
	let mut previous = square_or_open_air(block, target);
	let mut result = LineResult::Clear;
	let columns = std::iter::once(from).chain(LineWalk::new(from, to));
	for (index, (x, y)) in columns.enumerate() {
		if index > 0 {
			let Some(near) = square_or_open_air(block, SquarePos::new(x, y, level)) else {
				continue;
			};
			if let Some(far) = &previous {
				let step = rules.step(&near, far);
				if step.is_blocked() {
					return LineResult::Blocked;
				}
				result = result.then(step);
			}
			previous = Some(near);
		}
		while changes_made < levels_apart
			&& level_change_column(levels_apart, changes_made, length) <= index
		{
			let next_level = level + (viewer.z - level).signum();
			let (Some(here), Some(other)) =
				(previous.take(), square_or_open_air(block, SquarePos::new(x, y, next_level)))
			else {
				return LineResult::Blocked;
			};
			let (lower, upper) = if next_level > level {
				(&here, &other)
			} else {
				(&other, &here)
			};
			if level_step_blocked(lower, upper) {
				return LineResult::Blocked;
			}
			level = next_level;
			previous = Some(other);
			changes_made += 1;
		}
	}
	result
}

/// The index of the column of a line of `length` squares, counted from the target's own (0), in which it makes its `change`th change of level (from 0)
/// when the levels are `levels_apart` apart.
fn level_change_column(
	levels_apart: usize,
	change: usize,
	length: i32,
) -> usize {
	let (numerator, denominator) = LEVEL_CHANGE_SHARES[levels_apart - 1][change];
	(((2 * numerator * length + denominator) / (2 * denominator)).min(length)) as usize
}

/// The square at a position; open air where there is none above the ground; none where there is none at or below it.
fn square_or_open_air<B: SightSquares + ?Sized>(
	block: &B,
	pos: SquarePos,
) -> Option<Cow<'_, SightSquare>> {
	match block.square(pos) {
		Some(square) => Some(Cow::Borrowed(square)),
		None if pos.z > 0 => Some(Cow::Owned(SightSquare::new(pos, SquareFlags::NONE, Vec::new()))),
		None => None,
	}
}

/// Whether sight passes from `from` to `to` (x, y) on `level` of a world, for any caller that needs one line: zombies, the
/// shooting test, the Lua call `LosUtil.lineClear` (`spec/sim/vision.md` S5; its `ignoreDoors` is `options.ignore_doors`).
///
/// Reads only the squares near the line; a caller that asks many lines of one area builds a [`SightBlock`] once and uses
/// [`line_between`].
pub fn line_clear(
	world: &dyn WorldView,
	from: (i32, i32),
	to: (i32, i32),
	level: Level,
	options: LineOptions,
) -> LineResult {
	let margin = 1;
	let area = SquareArea::new(
		(from.0.min(to.0) - margin, from.1.min(to.1) - margin),
		(from.0.max(to.0) + margin + 1, from.1.max(to.1) + margin + 1),
	);
	let block = SightBlock::read(world, area, level..=level);
	line_between(&block, from, to, level, options)
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::logic::objects::SightSquare;
	use pz_world::{SquareArea, SquareFlags};

	fn walk(
		from: (i32, i32),
		to: (i32, i32),
	) -> Vec<(i32, i32)> {
		LineWalk::new(from, to).collect()
	}

	fn field(solid: &[(i32, i32)]) -> SightBlock {
		let mut block = SightBlock::empty(SquareArea::new((0, 0), (12, 12)), 0..=0);
		for y in 0..12 {
			for x in 0..12 {
				let flags = if solid.contains(&(x, y)) {
					SquareFlags::SOLID
				} else {
					SquareFlags::NONE
				};
				block.insert(SightSquare::new(SquarePos::new(x, y, 0), flags, Vec::new()));
			}
		}
		block
	}

	fn clear(
		block: &SightBlock,
		from: (i32, i32),
		to: (i32, i32),
	) -> bool {
		!line_between(block, from, to, 0, LineOptions::default()).is_blocked()
	}

	#[test]
	fn v12_a_straight_line_visits_one_square_per_step_and_ends_on_the_other_end() {
		assert_eq!(walk((2, 2), (5, 2)), [(3, 2), (4, 2), (5, 2)]);
		assert_eq!(walk((2, 2), (2, -1)), [(2, 1), (2, 0), (2, -1)]);
		assert_eq!(walk((2, 2), (2, 2)), []);
	}

	#[test]
	fn v12_a_line_through_a_corner_takes_the_lower_square() {
		// From (0, 0) to (2, 1) the centre line crosses x = 1.5 at y = 0.75... and passes the corner of (1, 0) and (1, 1)
		// only when the slope is one half at the middle step: (0.5, 0.5) to (2.5, 1.5) reaches x = 1.5 at y = 1.0, a corner.
		assert_eq!(walk((0, 0), (2, 1)), [(1, 0), (2, 1)]);
		// Going the other way along the same line the corner again takes the lower (north) square.
		assert_eq!(walk((2, 1), (0, 0)), [(1, 0), (0, 0)]);
		// A diagonal passes through the corners themselves and never needs the lower rule.
		assert_eq!(walk((0, 0), (3, 3)), [(1, 1), (2, 2), (3, 3)]);
		assert_eq!(walk((3, 3), (0, 0)), [(2, 2), (1, 1), (0, 0)]);
	}

	#[test]
	fn v12_with_equal_distances_the_y_axis_is_the_long_one_and_the_x_axis_follows() {
		assert_eq!(walk((0, 0), (-2, -2)), [(-1, -1), (-2, -2)]);
		assert_eq!(walk((5, 5), (3, 6)), [(4, 5), (3, 6)]);
	}

	#[test]
	fn a_solid_square_in_the_way_blocks_and_one_beside_the_line_does_not() {
		let block = field(&[(5, 4)]);
		assert!(!clear(&block, (8, 4), (2, 4)));
		assert!(clear(&block, (8, 3), (2, 3)));
		assert!(clear(&block, (8, 5), (2, 5)));
	}

	#[test]
	fn v12_the_target_square_itself_must_not_block() {
		let block = field(&[(8, 4)]);
		assert!(!clear(&block, (8, 4), (2, 4)));
	}

	#[test]
	fn the_viewers_own_square_is_always_clear() {
		let block = field(&[(4, 4)]);
		assert!(clear(&block, (4, 4), (4, 4)));
	}

	#[test]
	fn a_gap_in_the_middle_of_a_line_blocks_it() {
		let block = field(&[]);
		let mut holey = SightBlock::empty(SquareArea::new((0, 0), (12, 12)), 0..=0);
		for x in [0, 1, 3, 4] {
			holey.insert(SightSquare::new(SquarePos::new(x, 2, 0), SquareFlags::NONE, Vec::new()));
		}
		assert!(!clear(&holey, (4, 2), (0, 2)));
		assert!(clear(&block, (4, 2), (0, 2)));
	}

	/// Level 0 is open ground over x 0 to 20 and y 0 to 20; level 1 holds a roof of solid floor over x 6 to 10 and y 3 to 7 and nothing else
	/// (the rest of level 1 is open air: no squares).
	fn ground_and_roof() -> SightBlock {
		let mut block = SightBlock::empty(SquareArea::new((0, 0), (21, 21)), 0..=1);
		for y in 0..21 {
			for x in 0..21 {
				block.insert(SightSquare::new(
					SquarePos::new(x, y, 0),
					SquareFlags::NONE,
					Vec::new(),
				));
			}
		}
		for y in 3..8 {
			for x in 6..11 {
				block.insert(SightSquare::new(
					SquarePos::new(x, y, 1),
					SquareFlags::SOLID_FLOOR,
					Vec::new(),
				));
			}
		}
		block
	}

	fn ground_seen_from_roof(
		block: &SightBlock,
		target: (i32, i32),
	) -> bool {
		let line = line_between_levels(
			block,
			SquarePos::new(target.0, target.1, 0),
			SquarePos::new(8, 5, 1),
			LineOptions::default(),
		);
		!line.is_blocked()
	}

	#[test]
	fn v35_from_a_roof_the_ground_under_it_is_hidden_and_the_open_ground_is_seen() {
		let block = ground_and_roof();
		assert!(!ground_seen_from_roof(&block, (8, 6)), "under the roof");
		assert!(ground_seen_from_roof(&block, (8, 0)), "north of the roof");
		assert!(ground_seen_from_roof(&block, (1, 5)), "west of the roof");
		assert!(ground_seen_from_roof(&block, (8, 18)), "far south of the roof");
	}

	#[test]
	fn v35_the_ground_just_past_the_roofs_edge_is_in_its_shadow_and_further_off_is_not() {
		let block = ground_and_roof();
		// Three squares from the roof's far edge the line changes level over a square of the roof.
		assert!(!ground_seen_from_roof(&block, (8, 9)));
		assert!(ground_seen_from_roof(&block, (8, 12)));
	}

	#[test]
	fn v35_a_line_changes_level_in_the_square_three_eighths_of_the_way_from_the_target() {
		let column = |length: i32| level_change_column(1, 0, length);
		assert_eq!([column(0), column(1), column(2), column(7), column(8)], [0, 0, 1, 3, 3]);
	}

	#[test]
	fn v35_a_line_two_levels_apart_changes_level_at_an_eighth_and_at_three_quarters() {
		let columns =
			|length: i32| [level_change_column(2, 0, length), level_change_column(2, 1, length)];
		assert_eq!(columns(0), [0, 0]);
		assert_eq!(columns(8), [1, 6]);
		assert_eq!(columns(14), [2, 11]);
	}

	#[test]
	fn v35_sight_reaches_two_levels_through_open_air_and_no_further() {
		let block = SightBlock::empty(SquareArea::new((0, 0), (12, 12)), 0..=3);
		let mut ground = block.clone();
		for y in 0..12 {
			for x in 0..12 {
				ground.insert(SightSquare::new(
					SquarePos::new(x, y, 0),
					SquareFlags::NONE,
					Vec::new(),
				));
			}
		}
		let seen_from = |level: Level| {
			!line_between_levels(
				&ground,
				SquarePos::new(1, 1, 0),
				SquarePos::new(9, 1, level),
				LineOptions::default(),
			)
			.is_blocked()
		};
		assert!(seen_from(1) && seen_from(2));
		assert!(!seen_from(3), "three levels apart");
	}

	#[test]
	fn v35_looking_up_a_target_with_a_solid_floor_is_hidden_and_an_open_one_is_seen() {
		// The viewer stands on the ground next to the target, so the line changes level in the target's own column.
		let from_below = |block: &SightBlock, target: (i32, i32)| {
			!line_between_levels(
				block,
				SquarePos::new(target.0, target.1, 1),
				SquarePos::new(target.0, target.1 + 1, 0),
				LineOptions::default(),
			)
			.is_blocked()
		};
		let mut block = ground_and_roof();
		assert!(!from_below(&block, (8, 7)), "the underside of a roof is not seen");
		block.insert(SightSquare::new(SquarePos::new(8, 12, 1), SquareFlags::NONE, Vec::new()));
		assert!(from_below(&block, (8, 12)), "an open square above is");
		let glass = SquareFlags::SOLID_FLOOR.with(SquareFlags::TRANSPARENT_FLOOR);
		block.insert(SightSquare::new(SquarePos::new(8, 12, 1), glass, Vec::new()));
		assert!(from_below(&block, (8, 12)), "a floor that is see-through is");
	}

	#[test]
	fn v35_a_square_that_cannot_be_started_from_blocks_the_level_step() {
		let mut block = ground_and_roof();
		let mut stairs_top =
			SightSquare::new(SquarePos::new(8, 13, 0), SquareFlags::NONE, Vec::new());
		stairs_top.no_start = true;
		block.insert(stairs_top);
		let seen = !line_between_levels(
			&block,
			SquarePos::new(8, 13, 1),
			SquarePos::new(8, 14, 0),
			LineOptions::default(),
		)
		.is_blocked();
		assert!(!seen);
	}

	#[test]
	fn v35_a_missing_square_above_the_ground_is_open_air_and_below_it_a_gap() {
		let roof_level = |level: Level| {
			let mut block = SightBlock::empty(SquareArea::new((0, 0), (12, 12)), level..=level);
			for x in [0, 1, 7, 8] {
				block.insert(SightSquare::new(
					SquarePos::new(x, 2, level),
					SquareFlags::NONE,
					Vec::new(),
				));
			}
			!line_between(&block, (0, 2), (8, 2), level, LineOptions::default()).is_blocked()
		};
		assert!(roof_level(1), "a line over open air at level 1");
		assert!(!roof_level(-1), "a line through the earth at level -1");
		assert!(!roof_level(0), "a gap at the ground");
	}
}
