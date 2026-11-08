//! The line of sight between two squares on one level (spec `spec/render/vision.md` V12).
//!
//! The line is walked from the target square towards the viewer's square. Along the longer axis it takes one square per step;
//! the other coordinate is the floor of the line through the squares' centres, in exact arithmetic, and where the line lands
//! exactly on a square corner the lower (north or west) of the two squares is taken. Every step is tested with the edge rules
//! ([`crate::logic::step`]); the target itself must not block.
//!
//! This is the modelled rule: the game's own native rule differs from it at the edges of shadows (`render.vision.los.boundary.001`,
//! V13 and V29). Measured agreement of this model with the game's could-see flags: 98.19 percent of 31,478 squares in 36 scenes
//! (V12), 96.45 percent around isolated obstacles (V29). The boundary rule of the game is not derived.

use pz_world::{Level, SquareArea, SquarePos, WorldView};

use crate::logic::block::{SightBlock, SightSquares};
use crate::logic::step::{DiagonalTest, LineResult, StepRules};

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
/// in the middle of a line (a chunk not loaded) blocks it, as the reference model does.
pub fn line_between<B: SightSquares + ?Sized>(
	block: &B,
	from: (i32, i32),
	to: (i32, i32),
	level: Level,
	options: LineOptions,
) -> LineResult {
	let rules = StepRules::new(block, options.diagonal, options.ignore_doors);
	let mut previous = block.square(SquarePos::new(from.0, from.1, level));
	let mut result = LineResult::Clear;
	for (x, y) in LineWalk::new(from, to) {
		let Some(near) = block.square(SquarePos::new(x, y, level)) else {
			continue;
		};
		if let Some(far) = previous {
			let step = rules.step(near, far);
			if step.is_blocked() {
				return LineResult::Blocked;
			}
			result = result.then(step);
		}
		previous = Some(near);
	}
	result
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
}
