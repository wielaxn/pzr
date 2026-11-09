//! The factors on the walk and run variables that do not come from the body (spec player-locomotion PL-V4, PL-V5, PL-V9).
//!
//! The body's own terms (endurance, load, shoes, bags, injuries, wet ground) are in `pz-actors`; these apply to the numbers it works
//! out, in this order: the thermoregulator step, the tree factor, the slowed timer.

/// PL-V4: the tree sizes that slow the walker, with the factor on both variables. Sizes 1 and 2 are bushes and do not slow, 3 and 4
/// slow to 0.8 and 5 to 8 to 0.5. (Source only: the tile property `tree` holds the size; the speed measured on hedges is client-rates G8.)
const TREE_FACTOR_SMALL: f32 = 0.8;
const TREE_FACTOR_LARGE: f32 = 0.5;
/// PL-V4: the multipliers of the Park Ranger and the Lumberjack on the tree factor; the larger applies when both are held.
const PARK_RANGER_TREE_MULTIPLIER: f32 = 1.5;
const LUMBERJACK_TREE_MULTIPLIER: f32 = 1.2;
/// PL-V5: the walk and run variables while the slowed timer runs.
const SLOWED_VARIABLE_FACTOR: f32 = 0.05;

/// The walk and run variables.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WalkRun {
	pub walk: f32,
	pub run: f32,
}

/// What the factors read of the player's surroundings and state.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Surroundings {
	/// The size (1 to 8) of the tree on the player's square, if any.
	pub tree_size: Option<u8>,
	pub park_ranger: bool,
	pub lumberjack: bool,
	/// PL-V9: the hypothermia or hyperthermia moodle level (the higher of the two).
	pub thermal_moodle_level: u8,
	/// PL-V5: the slowed timer is running, and the factor that shortens the move vector (not used by the speed).
	pub slowed: bool,
}

/// PL-V9: the factor of the thermoregulator by moodle level: 1 at level 0 or 1, 0.66 at 2, 0.33 at 3, 0 at 4.
fn thermal_factor(level: u8) -> f32 {
	match level {
		0 | 1 => 1.0,
		2 => 0.66,
		3 => 0.33,
		_ => 0.0,
	}
}

/// PL-V4: the factor of the tree on the square.
fn tree_factor(surroundings: &Surroundings) -> f32 {
	let base = match surroundings.tree_size {
		Some(1) | Some(2) | None => return 1.0,
		Some(3) | Some(4) => TREE_FACTOR_SMALL,
		Some(_) => TREE_FACTOR_LARGE,
	};
	let multiplier = match (surroundings.park_ranger, surroundings.lumberjack) {
		(true, _) => PARK_RANGER_TREE_MULTIPLIER,
		(false, true) => LUMBERJACK_TREE_MULTIPLIER,
		(false, false) => 1.0,
	};
	base * multiplier
}

/// The variables the animation sees: the body's variables times the thermoregulator step, the tree factor and the slowed timer.
pub fn adjusted_variables(
	body: WalkRun,
	surroundings: &Surroundings,
) -> WalkRun {
	let mut factor = thermal_factor(surroundings.thermal_moodle_level) * tree_factor(surroundings);
	if surroundings.slowed {
		factor *= SLOWED_VARIABLE_FACTOR;
	}
	WalkRun {
		walk: body.walk * factor,
		run: body.run * factor,
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	const BODY: WalkRun = WalkRun {
		walk: 0.8,
		run: 0.65,
	};

	#[test]
	fn open_ground_changes_nothing() {
		assert_eq!(adjusted_variables(BODY, &Surroundings::default()), BODY);
	}

	/// PL-V4: bushes (sizes 1 and 2) do not slow, sizes 3 and 4 give 0.8, sizes 5 to 8 give 0.5.
	#[test]
	fn trees_slow_by_their_size() {
		let factor_at = |size| {
			adjusted_variables(
				BODY,
				&Surroundings {
					tree_size: Some(size),
					..Surroundings::default()
				},
			)
			.walk
				/ BODY.walk
		};
		for size in [1, 2] {
			assert!((factor_at(size) - 1.0).abs() < 1e-6);
		}
		for size in [3, 4] {
			assert!((factor_at(size) - 0.8).abs() < 1e-6);
		}
		for size in 5..=8 {
			assert!((factor_at(size) - 0.5).abs() < 1e-6);
		}
	}

	#[test]
	fn a_park_ranger_beats_a_lumberjack_in_trees() {
		let in_trees = |park_ranger, lumberjack, size| {
			adjusted_variables(
				BODY,
				&Surroundings {
					tree_size: Some(size),
					park_ranger,
					lumberjack,
					..Surroundings::default()
				},
			)
			.walk
				/ BODY.walk
		};
		assert!((in_trees(true, true, 5) - 0.75).abs() < 1e-6);
		assert!((in_trees(false, true, 5) - 0.6).abs() < 1e-6);
		assert!((in_trees(true, false, 3) - 1.2).abs() < 1e-6);
	}

	/// PL-V9: the thermoregulator steps, 0 at level 4 (the player cannot move by animation).
	#[test]
	fn the_thermoregulator_steps_by_moodle_level() {
		let at_level = |level| {
			adjusted_variables(
				BODY,
				&Surroundings {
					thermal_moodle_level: level,
					..Surroundings::default()
				},
			)
			.run
		};
		assert!((at_level(1) - 0.65).abs() < 1e-6);
		assert!((at_level(2) - 0.65 * 0.66).abs() < 1e-6);
		assert!((at_level(3) - 0.65 * 0.33).abs() < 1e-6);
		assert_eq!(at_level(4), 0.0);
	}

	#[test]
	fn the_slowed_timer_cuts_both_variables_to_a_twentieth() {
		let slowed = adjusted_variables(
			BODY,
			&Surroundings {
				slowed: true,
				..Surroundings::default()
			},
		);
		assert!((slowed.walk - 0.04).abs() < 1e-6 && (slowed.run - 0.0325).abs() < 1e-6);
	}
}
