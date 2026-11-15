//! The step that a low fence stops, and what lies beyond it (spec player-traversal TF7).
//!
//! A character that runs or sprints at a low fence does not stop but vaults it. The collision only says that the move is blocked by a
//! hoppable edge on one axis, and what lies on the far side; whether the character is running, which way it faces and what the vault
//! becomes belong to the player.

use super::cells::cell_of;
use super::step::test_step;
use crate::types::{Blocker, CollisionView, FarSquare, Side};

/// A step that a low fence stops on one axis, the other axis being free.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FenceBlock {
	/// The side of the character's square the fence is on.
	pub side: Side,
	/// What the character would land on.
	pub far: FarSquare,
}

/// TF7: whether the step from `old` is stopped by a low fence on exactly one of its axes: the step is blocked, the step of one axis alone is
/// blocked by a hoppable edge and the step of the other axis alone is free. The step is blocked where the step's own feeler says (a slanting
/// step meets the fence later than a straight one). A step into a corner where both axes are blocked, or one that something else than a
/// fence stops, is not a fence block.
pub fn fence_block(
	view: &dyn CollisionView,
	old: (f64, f64),
	step: (f64, f64),
) -> Option<FenceBlock> {
	if test_step(view, old, step).none() {
		return None;
	}
	let across = test_step(view, old, (step.0, 0.0)).across;
	let down = test_step(view, old, (0.0, step.1)).down;
	let (side, blocker) = match (across, down) {
		(Some(blocked), None) | (None, Some(blocked)) => blocked,
		_ => return None,
	};
	(blocker == Blocker::LowFence).then(|| FenceBlock {
		side,
		far: view.far_square(side.neighbour(cell_of(old))),
	})
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::logic::test_grid::Grid;

	const RUN_STEP: f64 = 0.07;

	#[test]
	fn a_step_into_a_low_fence_is_a_fence_block_on_that_side() {
		let view = Grid::default().low_fence_between((5, 4), (5, 3));
		let block = fence_block(&view, (5.5, 4.2), (0.0, -RUN_STEP));
		assert_eq!(
			block,
			Some(FenceBlock {
				side: Side::North,
				far: FarSquare::OPEN_GROUND
			})
		);
	}

	#[test]
	fn a_diagonal_step_blocked_on_one_axis_only_is_a_fence_block_on_that_axis() {
		let view = Grid::default().low_fence_between((5, 4), (5, 3));
		let step = (RUN_STEP * 0.7, -RUN_STEP * 0.7);
		let block = fence_block(&view, (5.5, 4.2), step).expect("fence block");
		assert_eq!(block.side, Side::North);
	}

	/// A slanting step meets the fence by the feeler along the step (0.5 tile times the cosine from the edge), not by the feeler of its
	/// northward part alone (golden `stop_sprint_d`: the vault starts 0.30 tile short of the edge at a slant of 45 degrees).
	#[test]
	fn a_slanting_step_is_a_fence_block_when_its_own_feeler_meets_the_fence() {
		let view = Grid::default().low_fence_between((5, 4), (5, 3));
		let slant = std::f64::consts::FRAC_1_SQRT_2;
		let step = (RUN_STEP * slant, -RUN_STEP * slant);
		assert_eq!(fence_block(&view, (5.5, 4.42), step), None, "the straight feeler would reach");
		assert!(fence_block(&view, (5.5, 4.30), step).is_some());
	}

	#[test]
	fn a_step_that_a_wall_stops_or_nothing_stops_is_not_a_fence_block() {
		let wall = Grid::default().wall_between((5, 4), (5, 3));
		assert_eq!(fence_block(&wall, (5.5, 4.2), (0.0, -RUN_STEP)), None);
		let open = Grid::default();
		assert_eq!(fence_block(&open, (5.5, 4.2), (0.0, -RUN_STEP)), None);
	}

	#[test]
	fn a_corner_where_both_axes_are_blocked_is_not_a_fence_block() {
		let view =
			Grid::default().low_fence_between((5, 4), (5, 3)).low_fence_between((5, 4), (6, 4));
		assert_eq!(fence_block(&view, (5.9, 4.2), (RUN_STEP * 0.7, -RUN_STEP * 0.7)), None);
	}

	#[test]
	fn the_far_square_is_what_the_view_says() {
		let view = Grid::default().low_fence_between((5, 4), (5, 3)).far_square_of(
			(5, 3),
			FarSquare {
				water: true,
				..FarSquare::OPEN_GROUND
			},
		);
		let block = fence_block(&view, (5.5, 4.2), (0.0, -RUN_STEP)).expect("fence block");
		assert!(!block.far.is_safe());
	}
}
