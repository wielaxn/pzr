//! The cone's axis fitted to the can-see flags of one update, the way `tests/oracle/motion/cone_report.py` does it (vision.md V37 b): the axis whose
//! cone has the fewest wrong could-see squares 5.0 to 9.3 squares away at the half angle 74.4 degrees (ties: the middle of the tied axes).

use crate::cone_face::{HALF_BLOCK, SIDE};

/// Nearest and farthest square, in squares from the player, that the fit uses.
const NEAREST: f64 = 5.0;
const FARTHEST: f64 = 9.3;
/// The half angle the fit assumes, in degrees (V27 at the cone value 144).
pub const FIT_HALF_ANGLE: f64 = 74.4;
const GRID_STEP: f64 = 0.5;
/// Fewer squares than this cannot fit an axis.
const LEAST_SQUARES: usize = 6;

/// A could-see square seen from the player: its bearing in degrees (world angle, from 0 up to 360) and whether it is seen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bearing {
	pub degrees: f64,
	pub seen: bool,
}

/// The flags of one update: row-major strings of the 19 by 19 block whose middle square is the square the player stands on (`block`), and the
/// player's place.
pub struct Flags<'a> {
	pub see: &'a str,
	pub could: &'a str,
	pub block: (i32, i32),
	pub place: (f64, f64),
}

/// The signed difference of two angles the short way round, in degrees from -180 up to 180.
pub fn wrap(degrees: f64) -> f64 {
	(degrees + 180.0).rem_euclid(360.0) - 180.0
}

/// The could-see squares 5.0 to 9.3 squares from the place, with their bearings.
pub fn bearings(flags: &Flags<'_>) -> Vec<Bearing> {
	let (bx, by) = flags.block;
	let (px, py) = flags.place;
	let mut out = Vec::new();
	for (index, (see, could)) in flags.see.bytes().zip(flags.could.bytes()).enumerate() {
		if could != b'1' {
			continue;
		}
		let (dy, dx) = (index / SIDE, index % SIDE);
		let sx = f64::from(bx + dx as i32 - HALF_BLOCK) + 0.5;
		let sy = f64::from(by + dy as i32 - HALF_BLOCK) + 0.5;
		let distance = (sx - px).hypot(sy - py);
		if (NEAREST..=FARTHEST).contains(&distance) {
			out.push(Bearing {
				degrees: (sy - py).atan2(sx - px).to_degrees().rem_euclid(360.0),
				seen: see == b'1',
			});
		}
	}
	out
}

fn wrong_squares(bearings: &[Bearing], axis: f64, half: f64) -> usize {
	bearings
		.iter()
		.filter(|b| (wrap(b.degrees - axis).abs() <= half) != b.seen)
		.count()
}

/// The fitted axis in degrees, or `None` with too few squares.
pub fn fit_axis(bearings: &[Bearing], half: f64) -> Option<f64> {
	if bearings.len() < LEAST_SQUARES {
		return None;
	}
	let steps = (360.0 / GRID_STEP) as usize;
	let counts: Vec<usize> = (0..steps)
		.map(|step| wrong_squares(bearings, step as f64 * GRID_STEP, half))
		.collect();
	let least = *counts.iter().min()?;
	let ties: Vec<f64> = (0..steps)
		.filter(|&step| counts[step] == least)
		.map(|step| step as f64 * GRID_STEP)
		.collect();
	let reference = ties[0];
	let relative: Vec<f64> = ties.iter().map(|tie| wrap(tie - reference)).collect();
	let lowest = relative.iter().cloned().fold(f64::INFINITY, f64::min);
	let highest = relative.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
	Some((reference + (lowest + highest) / 2.0).rem_euclid(360.0))
}

/// The widest seen and the narrowest unseen angle from the axis, in degrees: the bracket of the half angle the flags give.
pub fn half_angle_bracket(bearings: &[Bearing], axis: f64) -> (f64, f64) {
	let seen = bearings
		.iter()
		.filter(|b| b.seen)
		.map(|b| wrap(b.degrees - axis).abs());
	let unseen = bearings
		.iter()
		.filter(|b| !b.seen)
		.map(|b| wrap(b.degrees - axis).abs());
	(seen.fold(0.0, f64::max), unseen.fold(180.0, f64::min))
}

/// The axis fitted to one update's flags at the standard half angle.
pub fn axis_of(flags: &Flags<'_>) -> Option<f64> {
	fit_axis(&bearings(flags), FIT_HALF_ANGLE)
}
