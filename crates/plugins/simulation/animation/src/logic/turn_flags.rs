//! The turn-around flag of a character that walks or runs, and the twist it is made from (animation-state AS25).
//!
//! The twist is the shortest signed angle from the body angle at the end of the update before to the direction the keys give now. The
//! flag begins when the twist is past 110 degrees, goes on while it is past 45, and is cancelled for one update when the direction has
//! moved more than 90 degrees from the direction the turn-around began at. The numbers are single precision all through, the way the
//! original computes them, because the comparison with 90 degrees is decided by the rounding noise of the key directions.

use std::f32::consts::PI;

use pz_player::logic::shortest_angle::closest;

/// AS25 (c): a turn-around begins when the twist is past this many degrees.
pub const TURN_AROUND_STARTS_OVER_DEGREES: f32 = 110.0;

/// AS25 (c): a turn-around goes on while the twist is past this many degrees.
pub const TURN_AROUND_KEEPS_OVER_DEGREES: f32 = 45.0;

/// AS25 (c): the turn-around is cancelled when the direction is more than this many degrees from the one it began at.
pub const TURN_AROUND_CANCELLED_OVER_DEGREES: f32 = 90.0;

/// AS25 (a): the character is turning when the twist is past this many degrees.
pub const TURNING_OVER_DEGREES: f32 = 1.0;

/// AS25 (b): a turn is a 90-degree turn when the twist is past this many degrees, or when it was one in the update before.
pub const TURNING_90_OVER_DEGREES: f32 = 65.0;

/// A turn-around that has gone on or begun, as the flag of one update and the direction it began at.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TurnAround {
	pub up: bool,
	/// The direction (degrees) the turn-around began at; meaningful while `up` and after.
	pub start_direction: f32,
}

/// What one update did to the turn-around flag.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TurnAroundChange {
	None,
	/// The flag came up in this update (the event `Turn180Started`).
	Started,
	/// The flag was up and wanted but the direction moved away: it is down for this update (the event `Turn180TargetChanged`).
	TargetChanged,
}

impl TurnAround {
	pub const DOWN: TurnAround = TurnAround {
		up: false,
		start_direction: 0.0,
	};

	/// The flag of this update from the flag of the update before (AS25 c). `turning` is `isTurning`, `twist` the twist and `direction`
	/// the direction the keys give, both in degrees.
	pub fn next(
		self,
		turning: bool,
		twist: f32,
		direction: f32,
	) -> (TurnAround, TurnAroundChange) {
		let wanted = turning && twist.abs() > self.over_degrees();
		match (self.up, wanted) {
			(false, true) => (
				TurnAround {
					up: true,
					start_direction: direction,
				},
				TurnAroundChange::Started,
			),
			(true, true) if self.direction_moved_away(direction) => (
				TurnAround {
					up: false,
					..self
				},
				TurnAroundChange::TargetChanged,
			),
			(true, true) => (self, TurnAroundChange::None),
			(_, false) => (
				TurnAround {
					up: false,
					..self
				},
				TurnAroundChange::None,
			),
		}
	}

	fn over_degrees(self) -> f32 {
		if self.up {
			TURN_AROUND_KEEPS_OVER_DEGREES
		} else {
			TURN_AROUND_STARTS_OVER_DEGREES
		}
	}

	fn direction_moved_away(
		self,
		direction: f32,
	) -> bool {
		closest_degrees(self.start_direction, direction).abs() > TURN_AROUND_CANCELLED_OVER_DEGREES
	}
}

const DEGREES_TO_RADIANS: f32 = (std::f64::consts::PI / 180.0) as f32;

/// An angle in radians as degrees, single precision: the value the stock logs for the direction, the body angle and the twist.
pub fn degrees_of(radians: f32) -> f32 {
	let radians_to_degrees = 180.0f32 / PI;
	radians_to_degrees * radians
}

/// The shortest signed angle in degrees from `from` to `to`, the cancel step's route: both to radians, then the shortest angle of
/// [`closest`], back to degrees (animation-state AS25). The twist itself is taken in radians and has no use for this route.
pub fn closest_degrees(
	from: f32,
	to: f32,
) -> f32 {
	degrees_of(closest(DEGREES_TO_RADIANS * from, DEGREES_TO_RADIANS * to))
}

#[cfg(test)]
mod tests {
	use pz_player::logic::keys::MoveKeys;

	use super::*;

	/// The key sets by name, with the directions of the table.
	const W: f32 = -135.0;
	const W_D: f32 = -90.0;
	const D: f32 = -45.000004;
	const S_D: f32 = 0.0;
	const S: f32 = 45.000004;
	const S_A: f32 = 89.99999;
	const A: f32 = 135.0;
	const W_A: f32 = -180.0;

	fn cancels(
		start: f32,
		now: f32,
	) -> bool {
		let began = TurnAround {
			up: true,
			start_direction: start,
		};
		began.next(true, 100.0, now).1 == TurnAroundChange::TargetChanged
	}

	/// AS25: of the 16 ordered pairs of key sets 90 degrees apart only four cancel.
	#[test]
	fn only_four_of_the_pairs_ninety_degrees_apart_cancel() {
		let cancelling = [(W, A), (D, W), (S_A, W_A), (W_A, S_A)];
		let staying = [
			(W, D),
			(W_D, S_D),
			(W_D, W_A),
			(D, S),
			(S_D, W_D),
			(S_D, S_A),
			(S, D),
			(S, A),
			(S_A, S_D),
			(A, W),
			(A, S),
			(W_A, W_D),
		];
		for (start, now) in cancelling {
			assert!(cancels(start, now), "{start} to {now} cancels");
		}
		for (start, now) in staying {
			assert!(!cancels(start, now), "{start} to {now} stays");
		}
	}

	#[test]
	fn directions_more_than_ninety_apart_cancel_and_those_45_apart_never() {
		assert!(cancels(W, S_D), "135 apart");
		assert!(cancels(W, S), "180 apart");
		assert!(!cancels(W, W_D), "45 apart");
		assert!(!cancels(W, W_A), "45 apart");
	}

	#[test]
	fn the_flag_begins_over_110_degrees_goes_on_over_45_and_falls_below() {
		let down = TurnAround::DOWN;
		assert!(!down.next(true, 100.0, A).0.up);
		let (up, change) = down.next(true, 120.0, A);
		assert!(up.up && change == TurnAroundChange::Started);
		assert_eq!(up.start_direction, A);
		assert!(up.next(true, 50.0, A).0.up, "over 45 it goes on");
		assert!(!up.next(true, 44.0, A).0.up, "under 45 it falls");
		assert!(!up.next(false, 120.0, A).0.up, "a character that is not turning has none");
	}

	/// After a cancel the flag is down for one update and begins again when the twist is over 110 degrees (a new start direction).
	#[test]
	fn after_a_cancel_the_flag_begins_again_with_a_new_start_direction() {
		let began = TurnAround {
			up: true,
			start_direction: W,
		};
		let (down, change) = began.next(true, 150.0, S_D);
		assert!(!down.up && change == TurnAroundChange::TargetChanged);
		let (again, change) = down.next(true, 150.0, S_D);
		assert!(again.up && change == TurnAroundChange::Started);
		assert_eq!(again.start_direction, S_D);
	}

	/// The key sets' angles in radians (AS25a (2)), with the keys as W, A, S, D.
	fn wanted(letters: &str) -> f32 {
		let held = |letter: char| letters.contains(letter);
		let keys = MoveKeys {
			forward: held('W'),
			backward: held('S'),
			left: held('A'),
			right: held('D'),
		};
		keys.wanted_angle(false).expect("a direction")
	}

	/// AS25a (4): at a half turn between opposite key sets the twist is exactly minus pi, in both orders: the left clip.
	#[test]
	fn a_half_turn_between_opposite_key_sets_is_exactly_minus_pi() {
		let opposite = [("D", "A"), ("W", "S"), ("WD", "SA"), ("WA", "SD")];
		for (one, other) in opposite {
			assert_eq!(closest(wanted(one), wanted(other)), -PI, "{one} to {other}");
			assert_eq!(closest(wanted(other), wanted(one)), -PI, "{other} to {one}");
			assert_eq!(degrees_of(-PI), -180.0);
		}
	}

	/// AS25a (5): a body that has not reached the old direction has no half turn, and its twist has the plain sign.
	#[test]
	fn a_body_short_of_the_old_direction_has_the_plain_sign() {
		let twist = |body_degrees: f32, keys: &str| {
			degrees_of(closest(body_degrees.to_radians(), wanted(keys)))
		};
		assert!((twist(134.38, "D") + 179.38).abs() < 1e-3, "A to D, body 134.38");
		assert!((twist(-44.38, "A") - 179.38).abs() < 1e-3, "D to A, body -44.38");
		assert!((twist(-223.03, "D") - 178.03).abs() < 1e-3, "A to D, body beyond minus pi");
	}

	/// AS25a (2): the direction the cancel step and the log use is the wanted angle in degrees (the logged `angle` of AS25).
	#[test]
	fn the_logged_direction_of_a_key_set_is_its_wanted_angle_in_degrees() {
		for (letters, degrees) in [
			("W", W),
			("WD", W_D),
			("D", D),
			("SD", S_D),
			("S", S),
			("SA", S_A),
			("A", A),
			("WA", W_A),
		] {
			assert_eq!(degrees_of(wanted(letters)), degrees, "{letters}");
		}
	}

	#[test]
	fn the_twist_is_the_shortest_way_round() {
		assert!((closest_degrees(170.0, -170.0) - 20.0).abs() < 1e-3);
		assert!((closest_degrees(-170.0, 170.0) + 20.0).abs() < 1e-3);
		assert!((closest_degrees(0.0, 100.0) - 100.0).abs() < 1e-3);
	}
}
