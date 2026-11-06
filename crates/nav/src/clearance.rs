//! The straight run (spec N8): a run from one point to another is taken when a box swept along it overlaps no obstacle and
//! comes no nearer than the half width to any edge piece. Touching at exactly the half width is clear.

use crate::squares::Squares;
use crate::tunables::Tunables;
use crate::view::{Actor, EdgePiece, NavSquare};

/// Overlaps shorter than this are touches, not overlaps (the same slack as the fitted model).
const TOUCH_SLACK: f64 = 1e-9;
/// A direction component smaller than this counts as parallel to a side.
const PARALLEL_SLACK: f64 = 1e-12;

/// A point in square units.
pub type Point = (f64, f64);

/// Whether the character can walk the straight run from `a` to `b` on `level` without going near an obstacle.
pub fn run_is_clear(
	squares: &mut impl Squares,
	tunables: &Tunables,
	actor: Actor,
	level: i32,
	a: Point,
	b: Point,
) -> bool {
	if squares.run_enters_hull(level, a, b) {
		return false;
	}
	let half = tunables.half_width;
	let along_x = (b.0 - a.0).abs() >= (b.1 - a.1).abs();
	let (major_a, major_b) = if along_x { (a.0, b.0) } else { (a.1, b.1) };
	let first = (major_a.min(major_b) - half).floor() as i32 - 1;
	let last = (major_a.max(major_b) + half).ceil() as i32;
	for major in first..=last {
		let Some((low, high)) = minor_range_in_band(a, b, along_x, major, half) else {
			continue;
		};
		for minor in (low - half).floor() as i32 - 1..=(high + half).ceil() as i32 {
			let (x, y) = if along_x {
				(major, minor)
			} else {
				(minor, major)
			};
			let Some(square) = squares.square(x, y, level) else {
				continue;
			};
			if square_blocks_run(&square, tunables, actor, (x, y), a, b) {
				return false;
			}
		}
	}
	true
}

/// The stretch of the other axis that the run covers while its main coordinate is within `half` of the cell `major`.
fn minor_range_in_band(
	a: Point,
	b: Point,
	along_x: bool,
	major: i32,
	half: f64,
) -> Option<(f64, f64)> {
	let (major_a, major_b, minor_a, minor_b) = if along_x {
		(a.0, b.0, a.1, b.1)
	} else {
		(a.1, b.1, a.0, b.0)
	};
	let band_low = f64::from(major) - half;
	let band_high = f64::from(major) + 1.0 + half;
	let delta = major_b - major_a;
	let (mut t_low, mut t_high) = (0.0_f64, 1.0_f64);
	if delta.abs() < PARALLEL_SLACK {
		if major_a < band_low || major_a > band_high {
			return None;
		}
	} else {
		let t_enter = (band_low - major_a) / delta;
		let t_leave = (band_high - major_a) / delta;
		t_low = t_low.max(t_enter.min(t_leave));
		t_high = t_high.min(t_enter.max(t_leave));
	}
	if t_high < t_low {
		return None;
	}
	let at_low = minor_a + t_low * (minor_b - minor_a);
	let at_high = minor_a + t_high * (minor_b - minor_a);
	Some((at_low.min(at_high), at_low.max(at_high)))
}

fn square_blocks_run(
	square: &NavSquare,
	tunables: &Tunables,
	actor: Actor,
	(x, y): (i32, i32),
	a: Point,
	b: Point,
) -> bool {
	let half = tunables.half_width;
	let (left, top) = (f64::from(x), f64::from(y));
	let obstacle_in_way = tunables.stops_straight_run(square.obstacle, actor)
		&& hits_open_rect(
			a,
			b,
			(left - half, top - half, left + 1.0 + half, top + 1.0 + half),
		);
	let north_in_way = square.north != EdgePiece::None
		&& hits_open_rect(
			a,
			b,
			(left - half, top - half, left + 1.0 + half, top + half),
		);
	let west_in_way = square.west != EdgePiece::None
		&& hits_open_rect(
			a,
			b,
			(left - half, top - half, left + half, top + 1.0 + half),
		);
	obstacle_in_way || north_in_way || west_in_way
}

/// Whether the segment `a`-`b` passes through the inside of the rectangle (left, top, right, bottom).
fn hits_open_rect(a: Point, b: Point, rect: (f64, f64, f64, f64)) -> bool {
	let (left, top, right, bottom) = rect;
	let (dx, dy) = (b.0 - a.0, b.1 - a.1);
	let (mut t_low, mut t_high) = (0.0_f64, 1.0_f64);
	let sides = [
		(-dx, a.0 - left),
		(dx, right - a.0),
		(-dy, a.1 - top),
		(dy, bottom - a.1),
	];
	for (direction, room) in sides {
		if direction.abs() < PARALLEL_SLACK {
			if room <= TOUCH_SLACK {
				return false;
			}
			continue;
		}
		let t = room / direction;
		if direction < 0.0 {
			if t > t_high {
				return false;
			}
			t_low = t_low.max(t);
		} else {
			if t < t_low {
				return false;
			}
			t_high = t_high.min(t);
		}
	}
	t_high - t_low > TOUCH_SLACK
}
