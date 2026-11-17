//! What the walk along a route decides at one tick (spec player-locomotion PL-P1 to PL-P6): the direction to steer, the creep at the end and when the
//! walk is reported as over. Measured on the stock's player (the shipped walk action over the path-find behaviour, `tests/oracle/motion/walkto.lua`).

use std::f32::consts::PI;

use pz_collision::Side;
use pz_world::{DoorFound, SquarePos, WindowFound, WorldView};

use crate::ecs::components::Steer;
use crate::logic::gait::Gait;
use crate::logic::interact::{door_on_side, window_on_side};
use crate::logic::path_course::Crossing;
use crate::logic::shortest_angle::wrap_between;

/// Updates between the ask for a route and the first step when the route is found: the path finder answers three updates after it was asked (PL-P2).
pub const ROUTE_ANSWER_UPDATES: u64 = 3;

/// After the player stops at the end of the route it moves the rest of the way to the exact end point this far each update (PL-P3: 0.00391 along an
/// axis and 0.00414 along a diagonal, steps that are whole multiples of the float resolution at the coordinates measured, so the true creep is between
/// 0.0035 and 0.0044). fitted: the midpoint of what both measurements allow.
pub const CREEP_PER_UPDATE: f64 = 0.004;

/// The walk is reported as over this many updates after the player stopped, for a walk (PL-P4). fitted: 19 in every one of five walks of 1 to 10 squares.
pub const WALK_OVER_AFTER_UPDATES: u64 = 19;
/// The same for a run (43 in one walk of 6 squares with the run key held) and a sprint (58 in one with the sprint key held). fitted, single measurements.
pub const RUN_OVER_AFTER_UPDATES: u64 = 43;
pub const SPRINT_OVER_AFTER_UPDATES: u64 = 58;

/// A walk that has moved the player no further than this over [`STUCK_UPDATES`] updates while it steers has failed.
// pzr:dev D701 a walk whose steering moves the player less than 0.05 squares in 60 updates (a locked door, a window or a fence on the route, a body in the way) ends as failed, so the action queue behind it is never held for ever; the original's follower is not measured for this
pub const STUCK_DISTANCE: f64 = 0.05;
pub const STUCK_UPDATES: u32 = 60;

/// Watches whether a steered player gets anywhere.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct StuckWatch {
	from: (f64, f64),
	updates: u32,
}

impl StuckWatch {
	/// Notes where the player is at one tick of steering; true when it has been stuck for [`STUCK_UPDATES`].
	pub fn is_stuck_at(
		&mut self,
		at: (f64, f64),
	) -> bool {
		if (at.0 - self.from.0).hypot(at.1 - self.from.1) >= STUCK_DISTANCE {
			*self = StuckWatch {
				from: at,
				updates: 0,
			};
			return false;
		}
		self.updates += 1;
		self.updates >= STUCK_UPDATES
	}
}

/// The side of its first square that a crossing between two neighbouring squares is on.
fn side_of(crossing: Crossing) -> Option<Side> {
	match (crossing.to.0 - crossing.from.0, crossing.to.1 - crossing.from.1) {
		(1, 0) => Some(Side::East),
		(-1, 0) => Some(Side::West),
		(0, 1) => Some(Side::South),
		(0, -1) => Some(Side::North),
		_ => None,
	}
}

/// The window the route crosses at `crossing`, when there is one that can be climbed through (open, smashed or with the glass out, and not barricaded).
pub fn climbable_window_across(
	world: &dyn WorldView,
	level: i32,
	crossing: Crossing,
) -> Option<WindowFound> {
	let side = side_of(crossing)?;
	let window =
		window_on_side(world, SquarePos::new(crossing.from.0, crossing.from.1, level), side)?;
	window.state.is_passable().then_some(window)
}

/// The closed door the route crosses at `crossing`, when there is one.
pub fn closed_door_across(
	world: &dyn WorldView,
	level: i32,
	crossing: Crossing,
) -> Option<DoorFound> {
	let side = side_of(crossing)?;
	let door = door_on_side(world, SquarePos::new(crossing.from.0, crossing.from.1, level), side)?;
	(!door.state.open).then_some(door)
}

/// The updates after the stop at which the walk is reported over, by the gait the player stopped from.
pub fn over_after_updates(gait: Option<Gait>) -> u64 {
	match gait {
		Some(Gait::Run) => RUN_OVER_AFTER_UPDATES,
		Some(Gait::Sprint) => SPRINT_OVER_AFTER_UPDATES,
		_ => WALK_OVER_AFTER_UPDATES,
	}
}

/// The steering for a unit direction of travel: the direction itself and the angle the body turns to, single precision, from minus pi up to but not
/// including plus pi (east 0, a quarter turn south).
pub fn steer_along(direction: (f64, f64)) -> Steer {
	let angle = direction.1.atan2(direction.0) as f32;
	Steer {
		direction,
		wanted_angle: wrap_between(angle, -PI, PI),
	}
}

/// One creep step from `at` towards `point`: the whole way when it is not longer than a step.
pub fn creep_towards(
	at: (f64, f64),
	point: (f64, f64),
) -> (f64, f64) {
	let (dx, dy) = (point.0 - at.0, point.1 - at.1);
	let left = dx.hypot(dy);
	if left <= CREEP_PER_UPDATE {
		return point;
	}
	(at.0 + dx / left * CREEP_PER_UPDATE, at.1 + dy / left * CREEP_PER_UPDATE)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn east_is_angle_zero_and_south_a_quarter_turn() {
		assert_eq!(steer_along((1.0, 0.0)).wanted_angle, 0.0);
		assert!((steer_along((0.0, 1.0)).wanted_angle - std::f32::consts::FRAC_PI_2).abs() < 1e-6);
	}

	#[test]
	fn the_creep_ends_exactly_on_the_point() {
		let mut at = (10634.485, 9278.5);
		for _ in 0..20 {
			at = creep_towards(at, (10634.5, 9278.5));
		}
		assert_eq!(at, (10634.5, 9278.5));
	}

	#[test]
	fn a_run_and_a_sprint_are_over_later_than_a_walk() {
		assert!(over_after_updates(Some(Gait::Run)) > over_after_updates(Some(Gait::Walk)));
		assert!(over_after_updates(Some(Gait::Sprint)) > over_after_updates(Some(Gait::Run)));
		assert_eq!(over_after_updates(None), WALK_OVER_AFTER_UPDATES);
	}
}
