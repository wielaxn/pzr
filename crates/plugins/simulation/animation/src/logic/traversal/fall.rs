//! What a fall sets in the variables (player-traversal TV24 to TV27, TV37).

use pz_player::{FallReport, FallSeverity, LandingClass};

use super::variables::{
	FALL_ON_FRONT, FALL_SPEED_SEVERITY, FALLING, GET_UP_FROM_FALL, HARD_FALL, KNOCKED_DOWN,
	LAND_ANIM_FINISHED, LAND_LIGHT, SEVERE_FALL, turn_off,
};
use crate::ecs::components::animation_variables::AnimationVariables;

/// The word the animation data uses for a severity.
fn severity_word(severity: FallSeverity) -> &'static str {
	match severity {
		FallSeverity::None => "None",
		FallSeverity::Light => "Light",
		FallSeverity::Hard => "Hard",
		FallSeverity::Severe => "Severe",
		FallSeverity::Lethal => "Lethal",
	}
}

/// The landing's flags, which the landing clips and the machine read.
const LANDING_FLAGS: [&str; 7] = [
	HARD_FALL,
	SEVERE_FALL,
	LAND_LIGHT,
	LAND_ANIM_FINISHED,
	KNOCKED_DOWN,
	FALL_ON_FRONT,
	GET_UP_FROM_FALL,
];

/// A report of the fall: while the character is in the air `bFalling` is set with the severity of its speed, and a fall that begins puts
/// the flags of the last landing away (the landing clip sets `bLandAnimFinished` at its end: a flag left from before would end the next
/// landing at once); at the landing `bFalling` goes off and the class of the landing sets its flag, which chooses the landing clip.
pub fn apply_fall_report(
	report: FallReport,
	variables: &mut AnimationVariables,
) {
	match report {
		FallReport::Airborne {
			severity,
		} => {
			if !variables.flag(FALLING) {
				turn_off(&LANDING_FLAGS, variables);
			}
			variables.set_flag(FALLING, true);
			variables.set_text(FALL_SPEED_SEVERITY, severity_word(severity));
		}
		FallReport::Landed(landing) => {
			variables.set_flag(FALLING, false);
			let flag = match landing.class {
				LandingClass::Light => LAND_LIGHT,
				LandingClass::Hard => HARD_FALL,
				LandingClass::Severe => SEVERE_FALL,
			};
			variables.set_flag(flag, true);
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use pz_player::Landing;

	fn landed(class: LandingClass) -> FallReport {
		FallReport::Landed(Landing {
			impact_speed: 4.0,
			class,
			loss_request: 0.0,
		})
	}

	#[test]
	fn the_air_sets_the_falling_flag_and_the_severity() {
		let mut variables = AnimationVariables::default();
		apply_fall_report(
			FallReport::Airborne {
				severity: FallSeverity::Hard,
			},
			&mut variables,
		);
		assert!(variables.flag("bFalling"));
		assert_eq!(variables.text("FallSpeedSeverity"), "Hard");
	}

	#[test]
	fn each_class_of_landing_sets_its_own_flag_and_ends_the_falling_flag() {
		for (class, flag) in [
			(LandingClass::Light, "bLandLight"),
			(LandingClass::Hard, "bHardFall"),
			(LandingClass::Severe, "bHardFall2"),
		] {
			let mut variables = AnimationVariables::default();
			variables.set_flag("bFalling", true);
			apply_fall_report(landed(class), &mut variables);
			assert!(!variables.flag("bFalling"));
			assert!(variables.flag(flag), "{flag}");
		}
	}

	#[test]
	fn a_new_fall_puts_the_last_landing_away() {
		let mut variables = AnimationVariables::default();
		apply_fall_report(landed(LandingClass::Hard), &mut variables);
		variables.set_flag("bLandAnimFinished", true);
		apply_fall_report(
			FallReport::Airborne {
				severity: FallSeverity::None,
			},
			&mut variables,
		);
		assert!(!variables.flag("bHardFall") && !variables.flag("bLandAnimFinished"));
	}
}
