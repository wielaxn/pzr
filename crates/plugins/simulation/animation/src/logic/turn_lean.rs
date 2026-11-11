//! The sideways lean of the travel direction while a turn-around clip plays (spec animation-clips AC16, open question
//! `anim.root.turnlean.001`).
//!
//! The world movement of a walking or running turn-around goes along a fixed line for the whole clip, not along the turning body, and
//! that line is not the heading the turn began at: it is turned away from the direction the body turns, by a few degrees that shrink
//! as the clip plays (a left turn leans to the right of the old heading, a right turn to the left). Measured on the stock's own
//! recorded movement: 418 updates of the running left turn, 128 of the right turn, 33 and 43 of the walking ones (player_motion
//! captures `core-c`, `owner2-a`, `mash-a`; the lean is the angle of the logged movement vector minus the clip's own vector minus the
//! heading before the turn). It does not depend on the speed or the heading, and runs of one clip agree within 2 degrees.
//! What produces it is not known, so the lean is kept as the measured line per clip.

/// The lean of one clip as a broken line: `(seconds into the clip, degrees)` points in time order; before the first and after the last point
/// the end value holds. Positive degrees lean clockwise on the map (the way the body angle grows), negative counter-clockwise.
struct LeanLine {
	clip: &'static str,
	points: &'static [(f32, f32)],
}

const LEAN_LINES: [LeanLine; 8] = [
	LeanLine {
		clip: "Bob_RunToTurn180L",
		points: &[(0.10, 21.0), (0.35, 9.0), (0.55, 11.5)],
	},
	LeanLine {
		clip: "Bob_RunToTurn180R",
		points: &[(0.15, -10.7), (0.40, -5.0), (0.60, -2.0)],
	},
	LeanLine {
		clip: "Bob_IdleToRun180L",
		points: &[(0.10, 22.3), (0.20, 18.8), (0.30, 15.5), (0.35, 12.5)],
	},
	LeanLine {
		clip: "Bob_IdleToRun180R",
		points: &[(0.10, -22.3), (0.20, -18.8), (0.30, -15.5), (0.35, -12.5)],
	},
	LeanLine {
		clip: "Bob_IdleToWalk180L",
		points: &[(0.10, 21.2), (0.20, 17.5), (0.25, 16.3)],
	},
	LeanLine {
		clip: "Bob_IdleToWalk180R",
		points: &[(0.10, -23.6), (0.20, -19.3), (0.25, -18.0)],
	},
	LeanLine {
		clip: "Bob_WalkToTurn180L",
		points: &[(0.10, 9.1), (0.25, 4.7), (0.50, 1.5)],
	},
	LeanLine {
		clip: "Bob_WalkToTurn180R",
		points: &[(0.10, -22.7), (0.25, -16.0), (0.50, -8.5)],
	},
];

/// The lean of the movement of the clip `clip` at `seconds` into it, in radians; 0 for a clip that has no measured line.
pub fn turn_lean(
	clip: &str,
	seconds: f32,
) -> f32 {
	LEAN_LINES
		.iter()
		.find(|line| line.clip.eq_ignore_ascii_case(clip))
		.map_or(0.0, |line| line.degrees_at(seconds).to_radians())
}

impl LeanLine {
	fn degrees_at(
		&self,
		seconds: f32,
	) -> f32 {
		let first = self.points[0];
		let last = self.points[self.points.len() - 1];
		if seconds <= first.0 {
			return first.1;
		}
		self.points.windows(2).find(|pair| seconds <= pair[1].0).map_or(last.1, |pair| {
			let along = (seconds - pair[0].0) / (pair[1].0 - pair[0].0);
			pair[0].1 + (pair[1].1 - pair[0].1) * along
		})
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_running_left_turn_leans_clockwise_and_less_as_it_plays() {
		let early = turn_lean("Bob_RunToTurn180L", 0.12);
		let late = turn_lean("Bob_RunToTurn180L", 0.3);
		assert!(early > late && late > 0.0);
	}

	#[test]
	fn a_right_turn_leans_the_other_way() {
		assert!(turn_lean("Bob_RunToTurn180R", 0.2) < 0.0);
		assert!(turn_lean("Bob_WalkToTurn180R", 0.2) < 0.0);
	}

	#[test]
	fn the_ends_hold_outside_the_measured_stretch() {
		assert_eq!(turn_lean("Bob_RunToTurn180L", 0.0), turn_lean("Bob_RunToTurn180L", 0.1));
		assert_eq!(turn_lean("Bob_RunToTurn180L", 0.7), turn_lean("Bob_RunToTurn180L", 0.55));
	}

	#[test]
	fn a_clip_with_no_measured_line_does_not_lean() {
		assert_eq!(turn_lean("Bob_Run", 0.2), 0.0);
	}
}
