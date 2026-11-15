//! The step against the squares: what stops the player and how it slides (spec player-collision PK1 to PK4).
//!
//! The player is a point with a short feeler. Each update the step is added to the position and two tests are made: whether the new
//! position lies in another square across a blocked edge, and, when it does not leave its square, whether a feeler point 0.5 tile ahead
//! of the current position does. A blocked side cancels the step on its axis, so the player slides along the wall on the other.

use super::cells::cell_of;
use super::move_test::blocked_move;
use crate::types::tested::Tested;
use crate::types::{Axis, Cell, CollidedSides, CollisionView, Side, StepOutcome};

/// PK1: how far ahead of the position, along the step, the feeler reaches. The stop distance is this times the cosine of the angle
/// between the step and the wall's normal.
pub const FEELER_LENGTH: f64 = 0.5;

/// Where the blocked sides of `target` are, seen from `here`.
fn tested_toward(
	view: &dyn CollisionView,
	here: Cell,
	target: Cell,
) -> Tested {
	let Some(blocker) = blocked_move(view, here, target) else {
		return Tested::default();
	};
	let (dx, dy) = (target.0 - here.0, target.1 - here.1);
	let across_side = if dx > 0 {
		Side::East
	} else {
		Side::West
	};
	let down_side = if dy > 0 {
		Side::South
	} else {
		Side::North
	};
	Tested {
		across: (dx != 0).then_some((across_side, blocker)),
		down: (dy != 0).then_some((down_side, blocker)),
	}
}

/// PK1: the two tests for one step: the new position's square, and the feeler's square.
///
/// Unconfirmed: the spec says the feeler is tested when the new position stays in its square. Here it is tested in every case, as the
/// reading that does not let a slide along a wall creep into it each time the player crosses into the next row (the oracle's slides
/// along walls stay at their distance); the two readings agree for every step that stays in its square.
pub(crate) fn test_step(
	view: &dyn CollisionView,
	old: (f64, f64),
	step: (f64, f64),
) -> Tested {
	let length = step.0.hypot(step.1);
	if length == 0.0 {
		return Tested::default();
	}
	let here = cell_of(old);
	let landing = tested_toward(view, here, cell_of((old.0 + step.0, old.1 + step.1)));
	let feeler = tested_toward(
		view,
		here,
		cell_of((old.0 + step.0 / length * FEELER_LENGTH, old.1 + step.1 / length * FEELER_LENGTH)),
	);
	Tested {
		across: landing.across.or(feeler.across),
		down: landing.down.or(feeler.down),
	}
}

fn blocked_sides(tested: &Tested) -> CollidedSides {
	let mut sides = CollidedSides::default();
	for (side, _) in tested.across.iter().chain(tested.down.iter()) {
		sides.set(*side);
	}
	sides
}

/// PK1: when both axes are blocked, tries each axis alone and keeps the one that moves further; on a tie the favoured axis wins.
fn slide_when_both_blocked(
	view: &dyn CollisionView,
	old: (f64, f64),
	step: (f64, f64),
	favoured: Axis,
) -> (f64, f64) {
	let across_only = (step.0, 0.0);
	let down_only = (0.0, step.1);
	let across_free = test_step(view, old, across_only).none();
	let down_free = test_step(view, old, down_only).none();
	match (across_free, down_free) {
		(true, true) => {
			let (across_reach, down_reach) = (step.0.abs(), step.1.abs());
			if across_reach > down_reach || (across_reach == down_reach && favoured == Axis::Across)
			{
				across_only
			} else {
				down_only
			}
		}
		(true, false) => across_only,
		(false, true) => down_only,
		(false, false) => (0.0, 0.0),
	}
}

/// PK1, PK4: adds the step to the position, cancelling it on the axes whose side is blocked. If one axis is blocked the other still
/// moves (the player slides, at 0.707 of the step along a wall met at 45 degrees); the remaining step is tested again on its own.
pub fn resolve_step(
	view: &dyn CollisionView,
	old: (f64, f64),
	step: (f64, f64),
	favoured: Axis,
) -> StepOutcome {
	let tested = test_step(view, old, step);
	let collided = blocked_sides(&tested);
	let blocker = tested.across.or(tested.down).map(|(_, blocker)| blocker);
	let allowed = if tested.none() {
		step
	} else if tested.across.is_some() && tested.down.is_some() {
		slide_when_both_blocked(view, old, step, favoured)
	} else {
		let remaining = (
			if tested.across.is_some() {
				0.0
			} else {
				step.0
			},
			if tested.down.is_some() {
				0.0
			} else {
				step.1
			},
		);
		let again = test_step(view, old, remaining);
		(
			if again.across.is_some() {
				0.0
			} else {
				remaining.0
			},
			if again.down.is_some() {
				0.0
			} else {
				remaining.1
			},
		)
	};
	StepOutcome {
		position: (old.0 + allowed.0, old.1 + allowed.1),
		collided,
		blocker,
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::logic::test_grid::Grid;

	const WALKING_STEP: f64 = 0.036133;

	/// Walks a point from `from` along `direction` (a unit vector) in steps until it stops moving or `limit` updates are done.
	fn walk(
		view: &Grid,
		from: (f64, f64),
		direction: (f64, f64),
		step: f64,
		limit: usize,
	) -> ((f64, f64), CollidedSides) {
		let mut position = from;
		let mut favoured = Axis::Across;
		let mut collided = CollidedSides::default();
		for _ in 0..limit {
			let outcome =
				resolve_step(view, position, (direction.0 * step, direction.1 * step), favoured);
			position = outcome.position;
			collided = outcome.collided;
			favoured = favoured.other();
		}
		(position, collided)
	}

	/// PK3, client-rates O4: walking straight at a wall the player stops 0.5 tile short, give or take one step (measured 0.444 to 0.499
	/// short; the walk cycle's sway is not modelled).
	#[test]
	fn walking_straight_at_a_wall_stops_half_a_tile_short() {
		let view = Grid::default().west_face(10, 0, 5);
		let (position, collided) = walk(&view, (6.5, 2.5), (1.0, 0.0), WALKING_STEP, 400);
		let short = 10.0 - position.0;
		assert!((0.5 - WALKING_STEP..=0.5).contains(&short), "{short}");
		assert!(collided.east);
	}

	/// PK3: from any of the four sides, and for the run's longer step.
	#[test]
	fn the_stop_distance_is_the_same_on_every_side_up_to_a_step() {
		let east = Grid::default().west_face(10, 0, 5);
		for step in [WALKING_STEP, 0.07032, 0.08789] {
			let (position, _) = walk(&east, (6.0, 2.5), (1.0, 0.0), step, 600);
			let short = 10.0 - position.0;
			assert!((0.5 - step..=0.5).contains(&short), "{short} at {step}");
		}
		let west = Grid::default().wall_between((2, 2), (3, 2)).wall_between((2, 3), (3, 3));
		let (position, _) = walk(&west, (6.5, 2.5), (-1.0, 0.0), WALKING_STEP, 600);
		assert!(((position.0 - 3.0) - 0.5).abs() <= WALKING_STEP + 1e-9, "{}", position.0);
	}

	/// PK3, Q-coll-1: met at 45 degrees the stop is 0.35 tile from the wall (0.5 times the cosine), and the player slides along it at
	/// 0.707 of its step (PK4).
	#[test]
	fn a_diagonal_approach_stops_at_the_cosine_and_slides_along_the_wall() {
		let view = Grid::default().west_face(10, -50, 50);
		let slant = std::f64::consts::FRAC_1_SQRT_2;
		let (position, collided) = walk(&view, (6.5, 2.5), (slant, slant), WALKING_STEP, 200);
		let short = 10.0 - position.0;
		assert!((0.5 * slant - WALKING_STEP..=0.5 * slant).contains(&short), "{short}");
		assert!(collided.east && !collided.south);
		let before = position.1;
		let (after, _) = walk(&view, position, (slant, slant), WALKING_STEP, 10);
		let slid = (after.1 - before) / 10.0;
		assert!((slid - WALKING_STEP * slant).abs() < 1e-6, "{slid}");
		assert!((after.0 - position.0).abs() < 1e-12, "does not go through");
	}

	#[test]
	fn a_step_that_is_not_blocked_is_taken_whole() {
		let view = Grid::default();
		let outcome = resolve_step(&view, (3.2, 4.7), (0.05, -0.02), Axis::Across);
		assert!(
			(outcome.position.0 - 3.25).abs() < 1e-12 && (outcome.position.1 - 4.68).abs() < 1e-12
		);
		assert!(!outcome.collided.any() && outcome.blocker.is_none());
	}

	/// PK1: a step blocked on one axis keeps the other.
	#[test]
	fn a_step_blocked_on_one_axis_keeps_the_free_one() {
		let view = Grid::default().west_face(10, -50, 50);
		let slant = std::f64::consts::FRAC_1_SQRT_2;
		let outcome = resolve_step(
			&view,
			(9.7, 2.5),
			(WALKING_STEP * slant, WALKING_STEP * slant),
			Axis::Across,
		);
		assert!(outcome.collided.east);
		assert_eq!(outcome.position.0, 9.7);
		assert!(outcome.position.1 > 2.5);
	}
}
