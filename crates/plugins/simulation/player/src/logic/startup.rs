//! How the speed climbs after the keys go down and falls after they are released (spec client-rates G4).
//!
//! A held key does not reach its speed at once: the walk takes about 18 updates, the run climbs for 50 and overshoots by 17 percent
//! before it settles, the sprint takes about 35. The curves below are the mean speed of each window of five updates after the first
//! movement, from the rose runs of the stock client (golden `clean-20261105T080005Z-f14431`, tags `rose_{walk,run,sprint}_{S,NE,SW,SE,NW}`,
//! which agree to two digits), at the neutral variables; at other variables the curve keeps its shape and scales with the steady
//! speed. Times are in updates of 1/60 s, so the curve does not depend on the frame rate.

use super::gait::Gait;
use super::speed::{NEUTRAL_RUN_SPEED, NEUTRAL_SPRINT_SPEED, NEUTRAL_WALK_SPEED};

/// Updates a second the curves are measured in.
const CURVE_UPDATES_PER_SECOND: f64 = 60.0;

/// (update since the first movement, speed in squares a second): the centre of each window of five updates.
const WALK_CURVE: [(f64, f64); 5] =
	[(0.0, 0.0), (2.5, 0.25), (7.5, 1.08), (12.5, 1.94), (17.5, NEUTRAL_WALK_SPEED)];
const RUN_CURVE: [(f64, f64); 12] = [
	(0.0, 0.0),
	(2.5, 0.54),
	(7.5, 1.55),
	(12.5, 2.34),
	(17.5, 3.04),
	(22.5, 3.66),
	(27.5, 4.14),
	(32.5, 4.56),
	(37.5, 4.86),
	(42.5, 4.96),
	(47.5, 4.28),
	(52.5, NEUTRAL_RUN_SPEED),
];
const SPRINT_CURVE: [(f64, f64); 8] = [
	(0.0, 0.0),
	(2.5, 0.22),
	(7.5, 0.98),
	(12.5, 2.33),
	(17.5, 3.83),
	(22.5, 4.83),
	(27.5, 5.24),
	(32.5, NEUTRAL_SPRINT_SPEED),
];

/// The speed in squares a second falls this fast once the keys are released. Fitted to the tails of the rose runs: a run of 4.28 fell
/// to 2.41 and then 0.06 in two windows of five updates.
const STOPPING_DECELERATION: f64 = 25.0;

fn curve(gait: Gait) -> &'static [(f64, f64)] {
	match gait {
		Gait::Walk => &WALK_CURVE,
		Gait::Run => &RUN_CURVE,
		Gait::Sprint => &SPRINT_CURVE,
	}
}

fn neutral_speed(gait: Gait) -> f64 {
	match gait {
		Gait::Walk => NEUTRAL_WALK_SPEED,
		Gait::Run => NEUTRAL_RUN_SPEED,
		Gait::Sprint => NEUTRAL_SPRINT_SPEED,
	}
}

/// The share of the steady speed a gait has reached `updates` updates after it began; 1 once the curve has ended.
pub fn speed_share(
	gait: Gait,
	updates: f64,
) -> f64 {
	let points = curve(gait);
	let neutral = neutral_speed(gait);
	for pair in points.windows(2) {
		if updates <= pair[1].0 {
			let along = (updates - pair[0].0) / (pair[1].0 - pair[0].0);
			return (pair[0].1 + along * (pair[1].1 - pair[0].1)) / neutral;
		}
	}
	1.0
}

/// The update at which the rising part of the curve first reaches `share`: where a player that is already moving at that share joins
/// the curve of a new gait. A share beyond the highest the curve reaches joins it at the end.
fn updates_to_reach(
	gait: Gait,
	share: f64,
) -> f64 {
	let points = curve(gait);
	let neutral = neutral_speed(gait);
	for pair in points.windows(2) {
		let (from, to) = (pair[0].1 / neutral, pair[1].1 / neutral);
		if share <= to && to > from {
			return pair[0].0 + (share - from).max(0.0) / (to - from) * (pair[1].0 - pair[0].0);
		}
		if to < from {
			break;
		}
	}
	points[points.len() - 1].0
}

/// How fast the player is moving and how long its gait has been going.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Motion {
	gait: Option<Gait>,
	updates: f64,
	/// The speed of the last update in squares a second.
	pub speed: f64,
}

impl Motion {
	/// Moves the clock on by `seconds` and returns the speed of this update. `moving` is the gait wanted with its steady speed, or
	/// `None` when the keys are up.
	///
	/// Unconfirmed (open question): when the gait changes while the player moves, the new gait's curve is joined at the point where it
	/// has the speed the player already has; the stock's blend between clips was not measured.
	pub fn advance(
		&mut self,
		moving: Option<(Gait, f64)>,
		seconds: f64,
	) -> f64 {
		let Some((gait, steady)) = moving else {
			self.gait = None;
			self.speed = (self.speed - STOPPING_DECELERATION * seconds).max(0.0);
			return self.speed;
		};
		if self.gait != Some(gait) {
			let share = if steady > 0.0 {
				self.speed / steady
			} else {
				0.0
			};
			self.updates = updates_to_reach(gait, share);
			self.gait = Some(gait);
		}
		self.updates += seconds * CURVE_UPDATES_PER_SECOND;
		self.speed = speed_share(gait, self.updates) * steady;
		self.speed
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	const TICK: f64 = 1.0 / 60.0;

	fn run_for(
		gait: Gait,
		steady: f64,
		updates: usize,
		seconds: f64,
	) -> f64 {
		let mut motion = Motion::default();
		let mut covered = 0.0;
		for _ in 0..updates {
			covered += motion.advance(Some((gait, steady)), seconds) * seconds;
		}
		covered
	}

	/// Client-rates G4: the walk is at its speed after about 20 updates, the run overshoots to 4.9 near update 45 and is at 4.219 from
	/// update 55, the sprint is at its speed from update 35.
	#[test]
	fn the_curves_have_the_measured_shapes() {
		assert!(speed_share(Gait::Walk, 20.0) > 0.999);
		assert!(speed_share(Gait::Walk, 5.0) < 0.35);
		let overshoot = speed_share(Gait::Run, 42.5);
		assert!((overshoot - 4.96 / 4.219).abs() < 1e-9, "{overshoot}");
		assert!(speed_share(Gait::Run, 60.0) == 1.0);
		assert!(speed_share(Gait::Sprint, 20.0) < 0.9 && speed_share(Gait::Sprint, 40.0) == 1.0);
	}

	/// Client-rates G1: the first 1.6 seconds of a run cover the same distance at 30, 60 and 144 updates a second. The rose runs' windows
	/// (the curve above) give 6.06 tiles over 96 updates from the first movement, 3.79 tiles a second (G1's 4.09 started its stretch a few
	/// updates after the key).
	#[test]
	fn the_distance_covered_does_not_depend_on_the_update_rate() {
		let at =
			|rate: f64| run_for(Gait::Run, NEUTRAL_RUN_SPEED, (1.6 * rate) as usize, 1.0 / rate);
		let (thirty, sixty, hundred_forty_four) = (at(30.0), at(60.0), at(144.0));
		assert!((thirty - sixty).abs() / sixty < 0.03, "{thirty} {sixty}");
		assert!((hundred_forty_four - sixty).abs() / sixty < 0.01, "{hundred_forty_four} {sixty}");
		assert!((sixty / 1.6 - 3.79).abs() / 3.79 < 0.03, "{}", sixty / 1.6);
	}

	#[test]
	fn the_speed_scales_with_the_steady_speed_of_the_variables() {
		let mut slow = Motion::default();
		let mut fast = Motion::default();
		for _ in 0..90 {
			slow.advance(Some((Gait::Walk, 1.0)), TICK);
			fast.advance(Some((Gait::Walk, 2.0)), TICK);
		}
		assert!((slow.speed - 1.0).abs() < 1e-9 && (fast.speed - 2.0).abs() < 1e-9);
	}

	#[test]
	fn releasing_the_keys_stops_the_player_within_a_fifth_of_a_second() {
		let mut motion = Motion::default();
		for _ in 0..120 {
			motion.advance(Some((Gait::Sprint, NEUTRAL_SPRINT_SPEED)), TICK);
		}
		let mut updates = 0;
		while motion.advance(None, TICK) > 0.0 {
			updates += 1;
		}
		assert!(updates <= 13, "{updates}");
	}

	/// A player that is running and presses walk keeps its speed and slows towards the walk, it does not start from nothing.
	#[test]
	fn a_change_of_gait_joins_the_new_curve_at_the_speed_already_reached() {
		let mut motion = Motion::default();
		for _ in 0..120 {
			motion.advance(Some((Gait::Run, NEUTRAL_RUN_SPEED)), TICK);
		}
		let before = motion.speed;
		let after = motion.advance(Some((Gait::Sprint, NEUTRAL_SPRINT_SPEED)), TICK);
		assert!(after > 0.7 * before, "{before} then {after}");
	}
}
