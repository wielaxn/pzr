//! From the squares of a grid route to the corner points of a route (spec N7), and the player's smoothing of them (N11).

use crate::logic::clearance::{Point, run_is_clear};
use crate::logic::request::CornerFlags;
use crate::logic::search::GridStep;
use crate::logic::squares::Squares;
use crate::logic::tunables::Tunables;
use crate::logic::view::Actor;

/// A corner point while the route is being built, in square units.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Corner {
	/// East-west position.
	pub x: f64,
	/// North-south position.
	pub y: f64,
	/// The level.
	pub level: i32,
	/// Marks on the point.
	pub flags: CornerFlags,
}

impl Corner {
	/// The point of the centre of a square.
	pub fn centre_of(
		cell: (i32, i32, i32),
		flags: CornerFlags,
	) -> Corner {
		Corner {
			x: f64::from(cell.0) + 0.5,
			y: f64::from(cell.1) + 0.5,
			level: cell.2,
			flags,
		}
	}

	/// The point of a route step, with the crossing flag if it carries one.
	fn of_step(step: &GridStep) -> Corner {
		let flags = if step.crossed {
			CornerFlags::CROSSING
		} else {
			CornerFlags::default()
		};
		Corner {
			x: step.x,
			y: step.y,
			level: step.level,
			flags,
		}
	}

	/// The position as a point.
	pub fn point(&self) -> Point {
		(self.x, self.y)
	}
}

/// The flat distance between two corners (a change of level adds nothing).
pub fn flat_distance(
	a: &Corner,
	b: &Corner,
) -> f64 {
	((a.x - b.x).powi(2) + (a.y - b.y).powi(2)).sqrt()
}

/// Corner points of a grid route: a point only where the route turns, and always on both sides of a crossing and of a change of
/// level, and at every corner of a vehicle's outline. The point after a crossing carries [`CornerFlags::CROSSING`].
pub fn corners_of_grid_route(
	steps: &[GridStep],
	out: &mut Vec<Corner>,
) {
	out.clear();
	let Some(first) = steps.first() else {
		return;
	};
	out.push(Corner::of_step(first));
	for index in 1..steps.len().saturating_sub(1) {
		let previous = out.last().map_or((0.0, 0.0), Corner::point);
		if must_keep(&steps[index - 1], &steps[index], &steps[index + 1], previous) {
			out.push(Corner::of_step(&steps[index]));
		}
	}
	if steps.len() > 1 {
		out.push(Corner::of_step(&steps[steps.len() - 1]));
	}
}

fn must_keep(
	before: &GridStep,
	here: &GridStep,
	next: &GridStep,
	last_kept: (f64, f64),
) -> bool {
	let crossing_nearby = here.crossed || next.crossed;
	let level_changes = before.level != here.level || here.level != next.level;
	crossing_nearby || level_changes || here.outline_corner || turns_at(last_kept, here, next)
}

/// The route turns at `here` when the way from the last kept point to `here` and on to `next` is not one straight line in one direction.
fn turns_at(
	last_kept: (f64, f64),
	here: &GridStep,
	next: &GridStep,
) -> bool {
	let (ax, ay) = last_kept;
	let cross = (here.x - ax) * (next.y - here.y) - (here.y - ay) * (next.x - here.x);
	let dot = (here.x - ax) * (next.x - here.x) + (here.y - ay) * (next.y - here.y);
	cross != 0.0 || dot < 0.0
}

/// The player's route: the zombie's corner points smoothed once (spec N11). Going along them, a point is dropped when the run from
/// the last kept point to the point after it is clear.
pub fn smooth_once(
	squares: &mut impl Squares,
	tunables: &Tunables,
	actor: Actor,
	points: &[Corner],
	out: &mut Vec<Corner>,
) {
	out.clear();
	let Some(first) = points.first() else {
		return;
	};
	out.push(*first);
	for index in 1..points.len().saturating_sub(1) {
		let kept = out[out.len() - 1];
		let after = points[index + 1];
		if runs_clear(squares, tunables, actor, &kept, &after) {
			continue;
		}
		out.push(points[index]);
	}
	if points.len() > 1 {
		out.push(points[points.len() - 1]);
	}
}

/// Whether the straight run between two corners on one level is clear.
pub fn runs_clear(
	squares: &mut impl Squares,
	tunables: &Tunables,
	actor: Actor,
	a: &Corner,
	b: &Corner,
) -> bool {
	a.level == b.level && run_is_clear(squares, tunables, actor, a.level, a.point(), b.point())
}
