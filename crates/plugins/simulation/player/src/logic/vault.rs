//! When a run at a fence becomes a vault, how it comes out and how likely the stumble is (spec player-traversal TF7, TF8, TV6).

use std::f64::consts::{FRAC_PI_4, PI, TAU};

use pz_collision::{FarSquare, Side};
use pz_core::WorldRng;

use crate::logic::gait::Gait;
use crate::types::VaultOutcome;

/// TF7: the facing may be this far from the fence's normal: one of the eight directions either side of it. A little more, so that the
/// single-precision direction of a key pair still counts.
const FACING_REACH: f64 = FRAC_PI_4 + 1e-4;

/// TV4: where the character would cross the edge of its column it is held this far inside it.
const COLUMN_MARGIN: f64 = 0.05;

/// TF7: whether a character moving in `gait` vaults a fence it is blocked by: it runs or sprints. A walker stops short of the fence.
pub fn gait_vaults(gait: Option<Gait>) -> bool {
	matches!(gait, Some(Gait::Run | Gait::Sprint))
}

/// TF7: whether the character's facing is within one direction either side of the normal of the fence on `side`.
pub fn faces_the_fence(
	facing: f64,
	side: Side,
) -> bool {
	let apart = (facing - side.facing_angle()).rem_euclid(TAU);
	let apart = if apart > PI {
		TAU - apart
	} else {
		apart
	};
	apart <= FACING_REACH
}

/// TV4: a coordinate pulled back inside its square when it lies within [`COLUMN_MARGIN`] of the square's edge or beyond it.
pub fn held_inside_column(coordinate: f64) -> f64 {
	let column = coordinate.floor();
	coordinate.clamp(column + COLUMN_MARGIN, column + 1.0 - COLUMN_MARGIN)
}

/// TF8: a chance below this percent is no chance.
const NO_CHANCE: i32 = 0;
/// TF8: the draw is uniform over 0 to 99.
const DRAW_RANGE: u64 = 100;

/// What the stumble chance reads of the character (TF8).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct StumbleInputs {
	pub sprinting: bool,
	pub endurance_level: u8,
	pub drunk_level: u8,
	pub heavy_load_level: u8,
	pub clumsy: bool,
	pub graceful: bool,
	pub very_underweight: bool,
	pub obese: bool,
	pub overweight: bool,
	pub fitness_level: u8,
	/// The added pain of the lower torso, in points.
	pub lower_torso_pain: f32,
}

/// TF8: percent per level or trait.
const SPRINT_PERCENT: i32 = 10;
const ENDURANCE_PERCENT_PER_LEVEL: i32 = 10;
const DRUNK_PERCENT_PER_LEVEL: i32 = 10;
const HEAVY_LOAD_PERCENT_PER_LEVEL: i32 = 13;
const CLUMSY_PERCENT: i32 = 10;
const GRACEFUL_PERCENT: i32 = -10;
/// TF8: listed twice in the source, so it counts 30.
const VERY_UNDERWEIGHT_PERCENT: i32 = 30;
const OBESE_PERCENT: i32 = 20;
const OVERWEIGHT_PERCENT: i32 = 10;
/// TF8: pain of the lower torso above this adds a tenth of the excess.
const TORSO_PAIN_FREE_POINTS: f32 = 20.0;
const TORSO_PAIN_DIVISOR: f32 = 10.0;

/// TF8: the chance of the stumble in percent. The pain moodle's five percent a level is not here: the moodle is not modelled.
// pzr:dev D451 the chance has no term for the pain moodle (not modelled yet)
pub fn stumble_chance_percent(inputs: &StumbleInputs) -> i32 {
	let flag = |on: bool, percent: i32| {
		if on {
			percent
		} else {
			0
		}
	};
	let torso_pain =
		((inputs.lower_torso_pain - TORSO_PAIN_FREE_POINTS) / TORSO_PAIN_DIVISOR).max(0.0) as i32;
	let chance = flag(inputs.sprinting, SPRINT_PERCENT)
		+ ENDURANCE_PERCENT_PER_LEVEL * i32::from(inputs.endurance_level)
		+ DRUNK_PERCENT_PER_LEVEL * i32::from(inputs.drunk_level)
		+ HEAVY_LOAD_PERCENT_PER_LEVEL * i32::from(inputs.heavy_load_level)
		+ torso_pain
		+ flag(inputs.clumsy, CLUMSY_PERCENT)
		+ flag(inputs.graceful, GRACEFUL_PERCENT)
		+ flag(inputs.very_underweight, VERY_UNDERWEIGHT_PERCENT)
		+ flag(inputs.obese, OBESE_PERCENT)
		+ flag(inputs.overweight, OVERWEIGHT_PERCENT)
		- i32::from(inputs.fitness_level);
	chance.max(NO_CHANCE)
}

/// TF8: the vault stumbles when a uniform draw of 0 to 99 is below the chance.
pub fn stumbles(
	chance_percent: i32,
	rng: &mut WorldRng,
) -> bool {
	i64::from(chance_percent) > rng.below(DRAW_RANGE) as i64
}

/// TV6: how the vault comes out: over a counter it is no real vault; otherwise it succeeds unless the stumble is drawn.
pub fn vault_outcome(
	far: &FarSquare,
	stumble: impl FnOnce() -> bool,
) -> VaultOutcome {
	if far.counter {
		VaultOutcome::Obstacle
	} else if stumble() {
		VaultOutcome::Fall
	} else {
		VaultOutcome::Success
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn only_a_run_or_a_sprint_vaults() {
		assert!(gait_vaults(Some(Gait::Run)) && gait_vaults(Some(Gait::Sprint)));
		assert!(!gait_vaults(Some(Gait::Walk)) && !gait_vaults(None));
	}

	#[test]
	fn the_facing_may_be_one_direction_either_side_of_the_normal() {
		let north = Side::North.facing_angle();
		assert!(faces_the_fence(north, Side::North));
		assert!(faces_the_fence(north + FRAC_PI_4, Side::North));
		assert!(faces_the_fence(f64::from(-std::f32::consts::FRAC_PI_4), Side::North));
		assert!(faces_the_fence(north - FRAC_PI_4, Side::North));
		assert!(!faces_the_fence(0.0, Side::North), "east is two directions away");
		assert!(!faces_the_fence(Side::South.facing_angle(), Side::North));
		assert!(faces_the_fence(PI + FRAC_PI_4, Side::West));
		assert!(faces_the_fence(-PI + 0.01, Side::West), "the angle wraps");
	}

	#[test]
	fn a_coordinate_near_the_edge_of_its_column_is_held_inside_it() {
		assert_eq!(held_inside_column(10.5), 10.5);
		assert!((held_inside_column(10.99) - 10.95).abs() < 1e-12);
		assert!((held_inside_column(10.01) - 10.05).abs() < 1e-12);
	}

	#[test]
	fn a_sprint_at_fitness_five_stumbles_five_percent_and_a_run_never() {
		let sprint = StumbleInputs {
			sprinting: true,
			fitness_level: 5,
			..StumbleInputs::default()
		};
		assert_eq!(stumble_chance_percent(&sprint), 5);
		let run = StumbleInputs {
			sprinting: false,
			..sprint
		};
		assert_eq!(stumble_chance_percent(&run), 0);
	}

	#[test]
	fn the_terms_of_the_chance_add_up() {
		let worn = StumbleInputs {
			sprinting: true,
			endurance_level: 1,
			drunk_level: 2,
			heavy_load_level: 1,
			clumsy: true,
			obese: true,
			lower_torso_pain: 50.0,
			fitness_level: 3,
			..StumbleInputs::default()
		};
		assert_eq!(stumble_chance_percent(&worn), 10 + 10 + 20 + 13 + 3 + 10 + 20 - 3);
		let graceful = StumbleInputs {
			graceful: true,
			very_underweight: true,
			..StumbleInputs::default()
		};
		assert_eq!(stumble_chance_percent(&graceful), 20);
	}

	/// TV6 (measured): 2 of 43 sprint vaults stumbled, none of 49 run vaults; the chance is a draw of 0 to 99 under it.
	#[test]
	fn two_thousand_sprints_at_fitness_five_stumble_about_five_percent_and_runs_none() {
		let sprint = stumble_chance_percent(&StumbleInputs {
			sprinting: true,
			fitness_level: 5,
			..StumbleInputs::default()
		});
		let run = stumble_chance_percent(&StumbleInputs {
			fitness_level: 5,
			..StumbleInputs::default()
		});
		let mut rng = WorldRng::from_seed(2026);
		let sprint_falls = (0..2000).filter(|_| stumbles(sprint, &mut rng)).count();
		let run_falls = (0..2000).filter(|_| stumbles(run, &mut rng)).count();
		assert!((70..=130).contains(&sprint_falls), "{sprint_falls} of 2000");
		assert_eq!(run_falls, 0);
	}

	#[test]
	fn a_counter_beyond_makes_no_real_vault_and_the_stumble_is_asked_only_otherwise() {
		let counter = FarSquare {
			counter: true,
			..FarSquare::OPEN_GROUND
		};
		let never_asked = || panic!("a counter does not roll the stumble");
		assert_eq!(vault_outcome(&counter, never_asked), VaultOutcome::Obstacle);
		assert_eq!(vault_outcome(&FarSquare::OPEN_GROUND, || true), VaultOutcome::Fall);
		assert_eq!(vault_outcome(&FarSquare::OPEN_GROUND, || false), VaultOutcome::Success);
	}
}
