//! The character's height for one update: standing on a floor or a stairs, starting to fall, falling and landing (spec player-traversal
//! TF1, TV23, TV24; player-locomotion PL-M4).

use crate::logic::fall::{FallStep, step_fall};
use crate::types::Fall;

// pzr:dev D472 the feet within 0.05 level above a surface stand on it and within 0.05 below the floor above are carried up onto it; the original's tolerance is not measured
/// How far above a surface the feet may be and still stand on it, and how far below the next level's floor the feet may be and still be
/// carried up onto it. A stairs' surface falls by at most 0.017 of a level in one update of a sprint, so the character keeps its feet on
/// the stairs; a drop of a hundredth or two on plain ground is not a fall.
pub const STAND_TOLERANCE: f64 = 0.05;

/// The height of the ground level: a character at or just above it does not fall through a square that has no floor.
const GROUND_LEVEL: f64 = 0.0;

/// What the vertical part of an update did.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VerticalStep {
	/// The height in levels after the update.
	pub z: f64,
	/// The fall that goes on, if any.
	pub fall: Option<Fall>,
	/// What the update did that the animation must be told.
	pub event: Option<FallEvent>,
}

/// What an update of a fall tells the animation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FallEvent {
	/// The character counts as falling and is in the air at this speed.
	Airborne {
		speed: f64,
	},
	/// The character that counted as falling landed at this speed.
	Landed {
		impact_speed: f64,
	},
}

/// One update at height `z` with `fall` in progress. `floor(z, tolerance)` is the height of the highest surface at the character's place
/// that is not more than `tolerance` above `z`, or `None` when there is no floor to be found.
///
/// A character with no fall in progress stands on the surface within [`STAND_TOLERANCE`] and starts to fall when the surface is further
/// below, unless it is at the ground level; with no floor at all under it, it stays where it is. A character in a fall moves down by the fall's step and lands on the floor
/// that is at or below it.
pub fn vertical_step(
	z: f64,
	fall: Option<Fall>,
	seconds: f64,
	floor: impl Fn(f64, f64) -> Option<f64>,
) -> VerticalStep {
	let tolerance = if fall.is_some() {
		0.0
	} else {
		STAND_TOLERANCE
	};
	let Some(surface) = floor(z, tolerance) else {
		return standing(z);
	};
	match fall {
		Some(fall) => fall_update(z, fall, surface, seconds),
		None if z - surface <= STAND_TOLERANCE => standing(surface),
		// pzr:dev D470 a character on the ground level (height 0) over a square with no floor stands, though a level below holds a floor (basement stamping leaves wall pieces and bare squares on the ground level); no stock capture shows it
		None if z <= GROUND_LEVEL + STAND_TOLERANCE => standing(z),
		None => fall_update(z, Fall::RELEASED, surface, seconds),
	}
}

fn standing(z: f64) -> VerticalStep {
	VerticalStep {
		z,
		fall: None,
		event: None,
	}
}

fn fall_update(
	z: f64,
	fall: Fall,
	surface: f64,
	seconds: f64,
) -> VerticalStep {
	match step_fall(fall, z, surface, seconds) {
		FallStep::Airborne {
			height,
			fall: onward,
		} => VerticalStep {
			z: height,
			fall: Some(onward),
			event: onward.counts_as_falling.then_some(FallEvent::Airborne {
				speed: onward.speed,
			}),
		},
		FallStep::Landed {
			impact_speed,
		} => VerticalStep {
			z: surface,
			fall: None,
			event: fall.counts_as_falling.then_some(FallEvent::Landed {
				impact_speed,
			}),
		},
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	const SECONDS: f64 = 1.0 / 60.0;

	/// A floor at 0 under everything.
	fn ground(
		z: f64,
		tolerance: f64,
	) -> Option<f64> {
		(0.0 <= z + tolerance).then_some(0.0)
	}

	#[test]
	fn a_character_on_the_floor_stays_on_it() {
		let step = vertical_step(0.0, None, SECONDS, ground);
		assert_eq!(step, standing(0.0));
	}

	#[test]
	fn the_ground_level_over_a_bare_square_is_stood_on_but_a_height_over_it_falls() {
		let basement = |z: f64, tolerance: f64| (-1.0 <= z + tolerance).then_some(-1.0);
		assert_eq!(vertical_step(0.0, None, SECONDS, basement), standing(0.0));
		assert!(vertical_step(0.4, None, SECONDS, basement).fall.is_some());
	}

	#[test]
	fn a_character_at_the_ground_level_steps_down_onto_a_stairs_surface_just_below() {
		let stairs_below = |z: f64, tolerance: f64| (-0.01 <= z + tolerance).then_some(-0.01);
		let step = vertical_step(0.0, None, SECONDS, stairs_below);
		assert_eq!(step, standing(-0.01));
	}

	#[test]
	fn a_small_height_over_the_floor_is_not_a_fall() {
		let step = vertical_step(0.03, None, SECONDS, ground);
		assert_eq!(step.z, 0.0);
		assert_eq!(step.fall, None);
	}

	#[test]
	fn a_character_with_no_floor_under_it_stays_where_it_is() {
		let step = vertical_step(1.0, None, SECONDS, |_, _| None);
		assert_eq!(step, standing(1.0));
	}

	#[test]
	fn a_character_high_over_the_floor_falls_and_is_told_once_it_counts_as_falling() {
		let mut step = vertical_step(1.0, None, SECONDS, ground);
		assert!((step.z - 0.999305).abs() < 2e-6);
		assert_eq!(step.event, None);
		let mut updates = 1;
		while let Some(fall) = step.fall {
			step = vertical_step(step.z, Some(fall), SECONDS, ground);
			updates += 1;
			if updates == 23 {
				assert!(matches!(step.event, Some(FallEvent::Airborne { .. })));
			}
		}
		assert_eq!(updates, 38);
		assert!(matches!(step.event, Some(FallEvent::Landed { .. })));
		assert_eq!(step.z, 0.0);
	}

	#[test]
	fn a_short_fall_lands_without_telling_the_animation() {
		let mut step = vertical_step(0.3, None, SECONDS, ground);
		while let Some(fall) = step.fall {
			step = vertical_step(step.z, Some(fall), SECONDS, ground);
		}
		assert_eq!(step.event, None, "below the falling speed nothing is reported");
	}
}
