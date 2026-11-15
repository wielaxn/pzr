//! The fall under constant acceleration and how its speed is classed (spec player-traversal TF1, TF2, TV24).

use crate::types::{Fall, FallSeverity, LandingClass};

/// TF1: the fall speed grows by this much a second each second, in levels (one level is 1.0, three squares high). Confirmed on the client
/// by the airborne times 24, 30, 38, 48, 54, 62 updates for the heights 0.4, 0.6, 1.0, 1.6, 2.0, 2.6.
pub const FALL_ACCELERATION: f64 = 5.0010414;

/// TF2: the heights whose fall speeds bound the classes, in levels: the character counts as falling from the first, damage starts at the
/// second, a hard fall at the third, a severe one at the fourth and a lethal one at the fifth.
const FALLING_HEIGHT: f64 = 0.35;
const DAMAGE_HEIGHT: f64 = 0.5;
const HARD_HEIGHT: f64 = 1.5;
const SEVERE_HEIGHT: f64 = 2.5;
const LETHAL_HEIGHT: f64 = 3.5;

/// TF1: the speed a fall from `height` levels reaches.
pub fn speed_after_falling(height: f64) -> f64 {
	(2.0 * FALL_ACCELERATION * height).sqrt()
}

/// TF1: the speed from which the character counts as falling.
pub fn falling_speed() -> f64 {
	speed_after_falling(FALLING_HEIGHT)
}

/// TF2: the speed at which a landing starts to cost health.
pub fn damage_speed() -> f64 {
	speed_after_falling(DAMAGE_HEIGHT)
}

/// TF2: the speed at which a fall is hard (the damage formula's reference speed, TF3 step 1).
pub fn hard_speed() -> f64 {
	speed_after_falling(HARD_HEIGHT)
}

/// TF2: the speed at which a fall is lethal.
pub fn lethal_speed() -> f64 {
	speed_after_falling(LETHAL_HEIGHT)
}

/// TF2, TV37: how hard a fall at `speed` is. `None` below the damage speed (the first airborne node tests for it), then light, hard, severe
/// and lethal at the speeds of their heights.
pub fn severity(speed: f64) -> FallSeverity {
	if speed < damage_speed() {
		FallSeverity::None
	} else if speed < hard_speed() {
		FallSeverity::Light
	} else if speed < speed_after_falling(SEVERE_HEIGHT) {
		FallSeverity::Hard
	} else if speed < lethal_speed() {
		FallSeverity::Severe
	} else {
		FallSeverity::Lethal
	}
}

/// TF2, TV37: the class of a landing made at `speed`.
pub fn landing_class(speed: f64) -> LandingClass {
	match severity(speed) {
		FallSeverity::None | FallSeverity::Light => LandingClass::Light,
		FallSeverity::Hard => LandingClass::Hard,
		FallSeverity::Severe | FallSeverity::Lethal => LandingClass::Severe,
	}
}

/// What one update of a fall does.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FallStep {
	/// Still in the air at `height` levels, with the fall to go on.
	Airborne {
		height: f64,
		fall: Fall,
	},
	/// The move would carry the character below the floor: it lands on the floor, at the speed the fall had there.
	Landed {
		impact_speed: f64,
	},
}

/// TF1: one update of a fall from height `z`, over a floor at `floor` (at or below `z`), for `seconds`. The character moves down by its
/// speed times the step plus half the acceleration times the step squared; it lands in the update whose move would take it below the
/// floor, at the speed interpolated to the floor.
pub fn step_fall(
	fall: Fall,
	z: f64,
	floor: f64,
	seconds: f64,
) -> FallStep {
	let drop = fall.speed * seconds + 0.5 * FALL_ACCELERATION * seconds * seconds;
	if z - drop <= floor {
		let impact_speed = (fall.speed * fall.speed + 2.0 * FALL_ACCELERATION * (z - floor)).sqrt();
		return FallStep::Landed {
			impact_speed,
		};
	}
	let speed = fall.speed + FALL_ACCELERATION * seconds;
	FallStep::Airborne {
		height: z - drop,
		fall: Fall {
			speed,
			counts_as_falling: fall.counts_as_falling || speed >= falling_speed(),
		},
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	const SECONDS: f64 = 1.0 / 60.0;

	/// The updates from the release to the landing for a fall of `height` over a floor at 0.
	fn airborne_updates(height: f64) -> usize {
		let mut fall = Fall::RELEASED;
		let mut z = height;
		for update in 1..1000 {
			match step_fall(fall, z, 0.0, SECONDS) {
				FallStep::Airborne {
					height,
					fall: next,
				} => {
					z = height;
					fall = next;
				}
				FallStep::Landed {
					..
				} => return update,
			}
		}
		panic!("never landed");
	}

	/// TV24 (measured): the airborne times at the heights 0.4 to 2.6 are 24, 30, 38, 48, 54, 62 updates, and 66 at 3.0 (the capture).
	#[test]
	fn the_airborne_updates_are_the_measured_ones() {
		for (height, updates) in
			[(0.4, 24), (0.6, 30), (1.0, 38), (1.6, 48), (2.0, 54), (2.6, 62), (3.0, 66)]
		{
			assert_eq!(airborne_updates(height), updates, "a fall from {height}");
		}
	}

	/// The golden capture: the first updates of a fall from 1.0 are 0.999305, 0.997222, 0.993749, 0.988887 (z).
	#[test]
	fn the_first_heights_are_the_captured_ones() {
		let mut fall = Fall::RELEASED;
		let mut z = 1.0;
		let mut seen = Vec::new();
		for _ in 0..4 {
			let FallStep::Airborne {
				height,
				fall: next,
			} = step_fall(fall, z, 0.0, SECONDS)
			else {
				panic!("landed at once");
			};
			z = height;
			fall = next;
			seen.push(z);
		}
		for (got, wanted) in seen.iter().zip([0.999305, 0.997222, 0.993749, 0.988887]) {
			assert!((got - wanted).abs() < 2e-6, "{got} against {wanted}");
		}
	}

	/// TV24: the character counts as falling 22 updates after the first update below the start (the 23rd update of the fall).
	#[test]
	fn the_character_counts_as_falling_in_the_23rd_update() {
		let mut fall = Fall::RELEASED;
		let mut z = 2.0;
		let mut first = None;
		for update in 1..=30 {
			let FallStep::Airborne {
				height,
				fall: next,
			} = step_fall(fall, z, 0.0, SECONDS)
			else {
				panic!("landed");
			};
			z = height;
			fall = next;
			if fall.counts_as_falling && first.is_none() {
				first = Some(update);
			}
		}
		assert_eq!(first, Some(23));
	}

	/// TF1: the landing speed is the speed of the height fallen.
	#[test]
	fn the_impact_speed_is_the_speed_of_the_height_fallen() {
		let mut fall = Fall::RELEASED;
		let mut z = 2.0;
		loop {
			match step_fall(fall, z, 0.0, SECONDS) {
				FallStep::Airborne {
					height,
					fall: next,
				} => {
					z = height;
					fall = next;
				}
				FallStep::Landed {
					impact_speed,
				} => {
					assert!((impact_speed - speed_after_falling(2.0)).abs() < 1e-9);
					return;
				}
			}
		}
	}

	/// TF2 (thresholds): the edges of the classes in speeds.
	#[test]
	fn the_classes_follow_the_speeds_of_their_heights() {
		assert!((falling_speed() - 1.871).abs() < 1e-3);
		assert!((damage_speed() - 2.236).abs() < 1e-3);
		assert!((hard_speed() - 3.873).abs() < 1e-3);
		assert!((lethal_speed() - 5.917).abs() < 1e-3);
		assert_eq!(severity(speed_after_falling(0.4)), FallSeverity::None);
		assert_eq!(severity(speed_after_falling(0.51)), FallSeverity::Light);
		assert_eq!(severity(speed_after_falling(1.49)), FallSeverity::Light);
		assert_eq!(severity(speed_after_falling(1.51)), FallSeverity::Hard);
		assert_eq!(severity(speed_after_falling(2.49)), FallSeverity::Hard);
		assert_eq!(severity(speed_after_falling(2.51)), FallSeverity::Severe);
		assert_eq!(severity(speed_after_falling(3.49)), FallSeverity::Severe);
		assert_eq!(severity(speed_after_falling(3.51)), FallSeverity::Lethal);
		assert_eq!(landing_class(speed_after_falling(1.0)), LandingClass::Light);
		assert_eq!(landing_class(speed_after_falling(2.0)), LandingClass::Hard);
		assert_eq!(landing_class(speed_after_falling(2.6)), LandingClass::Severe);
		assert_eq!(landing_class(speed_after_falling(4.0)), LandingClass::Severe);
	}
}
