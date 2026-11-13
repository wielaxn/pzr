//! Whether sight passes from one square to a neighbour: the edge rules (spec `spec/render/vision.md` V1, V2, V11, V23).
//!
//! A step is tested from the square nearer the viewer (`near`) to the square nearer the target (`far`), as the line walk
//! meets them. Walls belong to the square they are drawn on and lie on its north or west edge; doors, windows and curtains
//! are edge objects ([`crate::logic::objects`]); solid and sight-blocking squares block the step into them unless either square is
//! marked `trans`; a diagonal step is blocked when any of the four orthogonal edges round the corner is blocked.

use pz_world::{Level, SquareFlags, SquarePos};

use crate::logic::block::{SightBlock, SightSquares};
use crate::logic::objects::{EdgeEffect, EdgeObjectKind, SightSquare};

/// How a line of sight ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineResult {
	/// Something on the line blocks it.
	Blocked,
	/// Nothing is in the way.
	Clear,
	/// Clear, and the line goes through a window.
	ClearThroughWindow,
	/// Clear, and the line goes through an open door.
	ClearThroughOpenDoor,
	/// Clear, and the line goes through a closed door that lets sight through (a glass door).
	ClearThroughClosedDoor,
}

impl LineResult {
	/// Whether anything blocks.
	pub fn is_blocked(self) -> bool {
		self == LineResult::Blocked
	}

	/// The result of a whole line from the results of its steps so far: a window beats an open door, a closed door beats an
	/// open door, and the first step that is not plain clear sets the result otherwise.
	pub(crate) fn then(
		self,
		step: LineResult,
	) -> LineResult {
		match (self, step) {
			(LineResult::Clear, step) => step,
			(LineResult::ClearThroughOpenDoor, LineResult::ClearThroughWindow) => step,
			(LineResult::ClearThroughOpenDoor, LineResult::ClearThroughClosedDoor) => step,
			(so_far, _) => so_far,
		}
	}
}

/// What an edge between two side neighbours lets pass.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdgePassage {
	/// A wall, a solid square, a shut door or a barricade stops both sight and light.
	Stopped,
	/// A shut curtain: it stops sight, and light passes at a third (`spec/render/lighting-grid.md` LG7).
	ShutCurtain,
	/// Sight and light pass; the result says how sight does.
	Open(LineResult),
}

/// What an edge is tested for: sight stops at solid squares too, light does not.
#[derive(Clone, Copy)]
enum Passing {
	Sight,
	Light,
}

/// How a diagonal step is tested.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DiagonalTest {
	/// From both squares of the step: the client's rule (V12).
	#[default]
	BothSides,
	/// From the square nearer the target only: the dedicated server's rule, a little more permissive at corners
	/// (`spec/sim/vision.md` S3a; reproduces the server's flags in two of the three measured scenes exactly).
	TargetSideOnly,
}

/// The rules of a step over a block of squares.
pub struct StepRules<'a, B: SightSquares + ?Sized = SightBlock> {
	block: &'a B,
	diagonal: DiagonalTest,
	ignore_doors: bool,
}

impl<B: SightSquares + ?Sized> Clone for StepRules<'_, B> {
	fn clone(&self) -> Self {
		*self
	}
}

impl<B: SightSquares + ?Sized> Copy for StepRules<'_, B> {}

impl<'a, B: SightSquares + ?Sized> StepRules<'a, B> {
	pub fn new(
		block: &'a B,
		diagonal: DiagonalTest,
		ignore_doors: bool,
	) -> StepRules<'a, B> {
		StepRules {
			block,
			diagonal,
			ignore_doors,
		}
	}

	/// The result of the step from `near` to `far`, neighbours on one level (a step of more than one square is blocked).
	pub fn step(
		&self,
		near: &SightSquare,
		far: &SightSquare,
	) -> LineResult {
		let (dx, dy) = (far.pos.x - near.pos.x, far.pos.y - near.pos.y);
		if dx.abs() > 1 || dy.abs() > 1 {
			return LineResult::Blocked;
		}
		if dx != 0 && dy != 0 {
			return self.diagonal_step(near, far, dx, dy);
		}
		self.edge(near, Some(far))
	}

	fn diagonal_step(
		&self,
		near: &SightSquare,
		far: &SightSquare,
		dx: i32,
		dy: i32,
	) -> LineResult {
		if self.diagonal == DiagonalTest::BothSides
			&& self.round_the_corner(near, dx, dy).is_blocked()
		{
			return LineResult::Blocked;
		}
		self.round_the_corner(far, -dx, -dy)
	}

	/// The diagonal step from `from` by (dx, dy): both orthogonal steps, then the diagonal edge itself.
	fn round_the_corner(
		&self,
		from: &SightSquare,
		dx: i32,
		dy: i32,
	) -> LineResult {
		let along_x = self.edge(from, self.neighbour(from, dx, 0));
		if along_x.is_blocked() {
			return LineResult::Blocked;
		}
		let along_y = self.edge(from, self.neighbour(from, 0, dy));
		if along_y.is_blocked() {
			return LineResult::Blocked;
		}
		if along_x == LineResult::ClearThroughWindow || along_y == LineResult::ClearThroughWindow {
			return LineResult::ClearThroughWindow;
		}
		self.edge(from, self.neighbour(from, dx, dy))
	}

	/// One edge between a square and a neighbour that may be absent (an absent square lets sight through).
	fn edge(
		&self,
		from: &SightSquare,
		to: Option<&SightSquare>,
	) -> LineResult {
		match self.edge_passage(from, to, Passing::Sight) {
			EdgePassage::Open(result) => result,
			EdgePassage::ShutCurtain | EdgePassage::Stopped => LineResult::Blocked,
		}
	}

	/// What crosses the edge between `near` and its side neighbour `far` for light: the edges that stop sight stop light too (walls, shut doors,
	/// barricades), except that a shut curtain lets a third of the light through, and a solid or sight-blocking square (furniture, a tree) lets
	/// light in (`spec/render/lighting-grid.md` LG7, `lighting.md` Li19: the squares of a room with furniture carry the flowed light).
	pub fn light_passage(
		&self,
		near: &SightSquare,
		far: &SightSquare,
	) -> EdgePassage {
		self.edge_passage(near, Some(far), Passing::Light)
	}

	fn edge_passage(
		&self,
		from: &SightSquare,
		to: Option<&SightSquare>,
		passing: Passing,
	) -> EdgePassage {
		let Some(to) = to else {
			return EdgePassage::Open(LineResult::Clear);
		};
		let mut result = LineResult::Clear;
		let mut shut_curtain = false;
		for (owner, owner_is_from) in [(from, true), (to, false)] {
			for object in &owner.objects {
				match object.effect(owner_is_from, from.pos, to.pos) {
					EdgeEffect::None => {}
					EdgeEffect::LetsThrough(through) => result = through,
					EdgeEffect::Blocks {
						is_door,
					} => {
						if matches!(object.kind, EdgeObjectKind::Curtain { .. }) {
							shut_curtain = true;
						} else if !(is_door && self.ignore_doors) {
							return EdgePassage::Stopped;
						}
					}
				}
			}
		}
		let stopped = match passing {
			Passing::Sight => self.static_blocked(from, to),
			Passing::Light => self.wall_between(from, to),
		};
		if stopped {
			EdgePassage::Stopped
		} else if shut_curtain {
			EdgePassage::ShutCurtain
		} else {
			EdgePassage::Open(result)
		}
	}

	/// Whether a wall stands on the edge between two side neighbours (V1), unless either square is transparent.
	fn wall_between(
		&self,
		from: &SightSquare,
		to: &SightSquare,
	) -> bool {
		if from.flags.has(SquareFlags::TRANS) || to.flags.has(SquareFlags::TRANS) {
			return false;
		}
		let (dx, dy) = (to.pos.x - from.pos.x, to.pos.y - from.pos.y);
		(dy < 0 && from.flags.has(SquareFlags::NORTH_WALL))
			|| (dx < 0 && from.flags.has(SquareFlags::WEST_WALL))
			|| (dy > 0 && to.flags.has(SquareFlags::NORTH_WALL))
			|| (dx > 0 && to.flags.has(SquareFlags::WEST_WALL))
	}

	/// The walls, solid squares and sight-blocking squares between two neighbours (V1).
	fn static_blocked(
		&self,
		from: &SightSquare,
		to: &SightSquare,
	) -> bool {
		if from.flags.has(SquareFlags::TRANS) || to.flags.has(SquareFlags::TRANS) {
			return false;
		}
		let (dx, dy) = (to.pos.x - from.pos.x, to.pos.y - from.pos.y);
		if self.wall_between(from, to) {
			return true;
		}
		if to.flags.has(SquareFlags::SOLID) || to.flags.has(SquareFlags::BLOCKS_SIGHT) {
			return true;
		}
		dx != 0 && dy != 0 && self.corner_blocked(from, to)
	}

	/// A diagonal step is blocked when any edge between the two squares and the two squares beside the corner is.
	fn corner_blocked(
		&self,
		from: &SightSquare,
		to: &SightSquare,
	) -> bool {
		let beside_in_y = self.block.square(SquarePos::new(from.pos.x, to.pos.y, from.pos.z));
		let beside_in_x = self.block.square(SquarePos::new(to.pos.x, from.pos.y, from.pos.z));
		[beside_in_y, beside_in_x]
			.into_iter()
			.flatten()
			.any(|beside| self.static_blocked(from, beside) || self.static_blocked(to, beside))
	}

	fn neighbour(
		&self,
		from: &SightSquare,
		dx: i32,
		dy: i32,
	) -> Option<&'a SightSquare> {
		self.block.square(SquarePos::new(from.pos.x + dx, from.pos.y + dy, from.pos.z))
	}
}

/// Whether sight passes between two squares of one column on neighbouring levels (V1, last rule): it is blocked by a solid floor
/// of the upper square that is not see-through, and by `noStart` on the lower square, going up or down alike. The lines of
/// [`crate::logic::line_between_levels`] take it where they change level (V35).
pub fn level_step_blocked(
	lower: &SightSquare,
	upper: &SightSquare,
) -> bool {
	debug_assert!(upper.pos.z > lower.pos.z as Level);
	let solid_floor_above = upper.flags.has(SquareFlags::SOLID_FLOOR)
		&& !upper.flags.has(SquareFlags::TRANSPARENT_FLOOR);
	solid_floor_above || lower.no_start
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::logic::objects::{EdgeObject, EdgeObjectKind};
	use pz_world::SquareArea;

	/// A 7 by 7 block of empty squares on level 0 with the given squares replaced; squares are (x, y, flags, objects).
	fn block_with(replaced: Vec<(i32, i32, SquareFlags, Vec<EdgeObject>)>) -> SightBlock {
		let mut block = SightBlock::empty(SquareArea::new((0, 0), (7, 7)), 0..=0);
		for y in 0..7 {
			for x in 0..7 {
				let pos = SquarePos::new(x, y, 0);
				block.insert(SightSquare::new(pos, SquareFlags::NONE, Vec::new()));
			}
		}
		for (x, y, flags, objects) in replaced {
			block.insert(SightSquare::new(SquarePos::new(x, y, 0), flags, objects));
		}
		block
	}

	fn step(
		block: &SightBlock,
		diagonal: DiagonalTest,
		from: (i32, i32),
		to: (i32, i32),
	) -> LineResult {
		let near = block.square(SquarePos::new(from.0, from.1, 0)).expect("near square");
		let far = block.square(SquarePos::new(to.0, to.1, 0)).expect("far square");
		StepRules::new(block, diagonal, false).step(near, far)
	}

	const BOTH: DiagonalTest = DiagonalTest::BothSides;

	#[test]
	fn v1_a_north_wall_blocks_the_steps_across_it_in_both_directions_and_nothing_else() {
		let block = block_with(vec![(3, 3, SquareFlags::NORTH_WALL, Vec::new())]);
		assert!(step(&block, BOTH, (3, 3), (3, 2)).is_blocked());
		assert!(step(&block, BOTH, (3, 2), (3, 3)).is_blocked());
		assert_eq!(step(&block, BOTH, (3, 3), (4, 3)), LineResult::Clear);
		assert_eq!(step(&block, BOTH, (3, 3), (3, 4)), LineResult::Clear);
	}

	#[test]
	fn v1_a_west_wall_blocks_east_west_steps() {
		let block = block_with(vec![(3, 3, SquareFlags::WEST_WALL, Vec::new())]);
		assert!(step(&block, BOTH, (3, 3), (2, 3)).is_blocked());
		assert!(step(&block, BOTH, (2, 3), (3, 3)).is_blocked());
		assert_eq!(step(&block, BOTH, (3, 3), (3, 2)), LineResult::Clear);
	}

	#[test]
	fn v1_a_solid_or_sight_blocking_square_blocks_the_step_into_it_unless_trans() {
		for flags in [SquareFlags::SOLID, SquareFlags::BLOCKS_SIGHT] {
			let block = block_with(vec![(3, 3, flags, Vec::new())]);
			assert!(step(&block, BOTH, (2, 3), (3, 3)).is_blocked());
			let trans = block_with(vec![(3, 3, flags.with(SquareFlags::TRANS), Vec::new())]);
			assert_eq!(step(&trans, BOTH, (2, 3), (3, 3)), LineResult::Clear);
		}
	}

	#[test]
	fn v1_a_diagonal_step_is_blocked_by_any_edge_round_the_corner() {
		// A west wall on (3, 2) lies between (2, 2) and (3, 2): a diagonal from (3, 3) to (2, 2)... via (2, 3) is clear, via (3, 2) not.
		let block = block_with(vec![(3, 2, SquareFlags::WEST_WALL, Vec::new())]);
		assert!(step(&block, BOTH, (3, 3), (2, 2)).is_blocked());
		let open = block_with(Vec::new());
		assert_eq!(step(&open, BOTH, (3, 3), (2, 2)), LineResult::Clear);
	}

	#[test]
	fn s3a_the_server_tests_a_diagonal_step_from_one_side_and_so_lets_through_what_only_the_other_side_catches()
	 {
		// A closed curtain hangs on the far side of the north wall of (3, 2), the square beside the corner of the diagonal step
		// from (3, 3) to (2, 2). The client's test from the near square meets it; the server's test from (2, 2) does not.
		let curtain = EdgeObject {
			kind: EdgeObjectKind::Curtain {
				closed: true,
				far_side: true,
			},
			north: true,
		};
		let block = block_with(vec![(3, 2, SquareFlags::NONE, vec![curtain])]);
		assert!(step(&block, BOTH, (3, 3), (2, 2)).is_blocked());
		assert_eq!(step(&block, DiagonalTest::TargetSideOnly, (3, 3), (2, 2)), LineResult::Clear);
		// Where both sides meet the same thing the two rules agree.
		let walled = block_with(vec![(3, 2, SquareFlags::WEST_WALL, Vec::new())]);
		assert!(step(&walled, BOTH, (3, 3), (2, 2)).is_blocked());
		assert!(step(&walled, DiagonalTest::TargetSideOnly, (3, 3), (2, 2)).is_blocked());
	}

	#[test]
	fn v2_windows_report_clear_through_window_and_doors_report_how() {
		let window = EdgeObject {
			kind: EdgeObjectKind::Window,
			north: true,
		};
		let block = block_with(vec![(3, 3, SquareFlags::HAS_WINDOW, vec![window])]);
		assert_eq!(step(&block, BOTH, (3, 3), (3, 2)), LineResult::ClearThroughWindow);
		let door = EdgeObject {
			kind: EdgeObjectKind::Door {
				open: false,
				glass: false,
			},
			north: true,
		};
		let closed = block_with(vec![(3, 3, SquareFlags::HAS_DOOR, vec![door])]);
		assert!(step(&closed, BOTH, (3, 3), (3, 2)).is_blocked());
		let near = closed.square(SquarePos::new(3, 3, 0)).expect("door square");
		let far = closed.square(SquarePos::new(3, 2, 0)).expect("far square");
		let ignoring = StepRules::new(&closed, BOTH, true);
		assert_eq!(ignoring.step(near, far), LineResult::Clear);
	}

	#[test]
	fn a_step_of_two_squares_is_blocked_and_the_results_of_a_line_combine_by_strength() {
		let block = block_with(Vec::new());
		assert!(step(&block, BOTH, (1, 1), (3, 1)).is_blocked());
		let open = LineResult::ClearThroughOpenDoor;
		assert_eq!(LineResult::Clear.then(open), open);
		assert_eq!(open.then(LineResult::ClearThroughWindow), LineResult::ClearThroughWindow);
		assert_eq!(
			open.then(LineResult::ClearThroughClosedDoor),
			LineResult::ClearThroughClosedDoor
		);
		assert_eq!(LineResult::ClearThroughWindow.then(open), LineResult::ClearThroughWindow);
		assert_eq!(open.then(LineResult::Clear), open);
	}

	#[test]
	fn v1_a_level_step_is_blocked_by_a_solid_floor_above_or_no_start_below() {
		let at = |z, flags| SightSquare::new(SquarePos::new(0, 0, z), flags, Vec::new());
		let ground = at(0, SquareFlags::NONE);
		assert!(!level_step_blocked(&ground, &at(1, SquareFlags::NONE)));
		assert!(level_step_blocked(&ground, &at(1, SquareFlags::SOLID_FLOOR)));
		let glass_floor = SquareFlags::SOLID_FLOOR.with(SquareFlags::TRANSPARENT_FLOOR);
		assert!(!level_step_blocked(&ground, &at(1, glass_floor)));
		let mut stairs_start = at(0, SquareFlags::NONE);
		stairs_start.no_start = true;
		assert!(level_step_blocked(&stairs_start, &at(1, SquareFlags::NONE)));
	}
	fn passage(
		block: &SightBlock,
		from: (i32, i32),
		to: (i32, i32),
	) -> EdgePassage {
		let near = block.square(SquarePos::new(from.0, from.1, 0)).expect("near square");
		let far = block.square(SquarePos::new(to.0, to.1, 0)).expect("far square");
		StepRules::new(block, BOTH, false).light_passage(near, far)
	}

	#[test]
	fn lg7_a_shut_curtain_stops_sight_and_is_reported_as_a_curtain() {
		let curtain = |closed| EdgeObject {
			kind: EdgeObjectKind::Curtain {
				closed,
				far_side: false,
			},
			north: true,
		};
		let shut = block_with(vec![(3, 3, SquareFlags::NONE, vec![curtain(true)])]);
		assert_eq!(passage(&shut, (3, 3), (3, 2)), EdgePassage::ShutCurtain);
		assert_eq!(
			passage(&shut, (3, 2), (3, 3)),
			EdgePassage::ShutCurtain,
			"the same from the other side"
		);
		assert!(
			step(&shut, BOTH, (3, 3), (3, 2)).is_blocked(),
			"sight does not pass a shut curtain"
		);
		let open = block_with(vec![(3, 3, SquareFlags::NONE, vec![curtain(false)])]);
		assert_eq!(passage(&open, (3, 3), (3, 2)), EdgePassage::Open(LineResult::Clear));
	}

	#[test]
	fn lg7_light_enters_a_solid_square_where_sight_does_not() {
		let furniture = block_with(vec![(3, 3, SquareFlags::SOLID, Vec::new())]);
		assert!(step(&furniture, BOTH, (2, 3), (3, 3)).is_blocked());
		assert_eq!(passage(&furniture, (2, 3), (3, 3)), EdgePassage::Open(LineResult::Clear));
	}

	#[test]
	fn lg7_a_wall_behind_a_curtain_still_stops_the_light() {
		let curtain = EdgeObject {
			kind: EdgeObjectKind::Curtain {
				closed: true,
				far_side: false,
			},
			north: true,
		};
		let walled = block_with(vec![(3, 3, SquareFlags::NORTH_WALL, vec![curtain])]);
		assert_eq!(passage(&walled, (3, 3), (3, 2)), EdgePassage::Stopped);
		assert_eq!(
			passage(&walled, (3, 3), (4, 3)),
			EdgePassage::Open(LineResult::Clear),
			"a step along the wall is open"
		);
	}
}
