//! The animation variables of a player that aims: the aim stance, the strafe and the idle speed of the aim clips (player-locomotion PL-A1 to
//! PL-A3, PL-V8). The player plugin works out the numbers; this copies them where the state machine's conditions and the strafe nodes' blends
//! read them.

use pz_player::StrafeVariables;

use crate::ecs::components::animation_variables::AnimationVariables;

/// PL-V8: the idle speed variable at endurance level 0 and what each level adds (measured 0.01, 0.26, 0.51, 0.76, 1.01).
const IDLE_SPEED_AT_LEVEL_0: f32 = 0.01;
const IDLE_SPEED_PER_ENDURANCE_LEVEL: f32 = 0.25;

/// The variable the strafe and aim nodes choose their kind of clip by, and its value for bare hands (the empty string).
const WEAPON_VARIABLE: &str = "Weapon";
const UNARMED: &str = "";

/// The aim clips tilt up and down by this angle (degrees, 0 level). Nothing aims up or down yet: the aim point is at the height of the chest.
const LEVEL_AIM_ANGLE: f32 = 0.0;

/// PL-V8: the variable the idle and the aim nodes' speed scale reads, from the endurance moodle level.
pub fn idle_speed(endurance_level: u8) -> f32 {
	IDLE_SPEED_AT_LEVEL_0 + IDLE_SPEED_PER_ENDURANCE_LEVEL * f32::from(endurance_level)
}

/// Sets `aim` (the aim stance), the strafe variables (`isStrafing`, `StrafeSpeed`, and `DeltaX` and `DeltaY`, the move direction in the
/// body's frame the strafe nodes blend by), the tilt of the aim (`verticalAimAngle`), `IdleSpeed` and `Weapon`, which is empty for bare hands (what
/// is in the hands is not modelled yet: the kinds of weapon come with the armed player).
pub fn apply_aim_variables(
	variables: &mut AnimationVariables,
	aiming: bool,
	strafe: &StrafeVariables,
	endurance_level: u8,
) {
	variables.set_flag("aim", aiming);
	variables.set_flag("isStrafing", strafe.strafing);
	variables.set_number("StrafeSpeed", strafe.speed);
	variables.set_number("DeltaX", strafe.delta_x);
	variables.set_number("DeltaY", strafe.delta_y);
	variables.set_number("verticalAimAngle", LEVEL_AIM_ANGLE);
	variables.set_number("IdleSpeed", idle_speed(endurance_level));
	variables.set_text(WEAPON_VARIABLE, UNARMED);
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_idle_speed_follows_the_endurance_level() {
		let measured = [0.01, 0.26, 0.51, 0.76, 1.01];
		for (level, want) in measured.into_iter().enumerate() {
			assert!((idle_speed(level as u8) - want).abs() < 1e-6, "level {level}");
		}
	}

	#[test]
	fn the_aim_and_strafe_variables_are_copied() {
		let mut variables = AnimationVariables::default();
		let strafe = StrafeVariables {
			strafing: true,
			speed: 0.72,
			delta_x: -0.28,
			delta_y: 0.96,
		};
		apply_aim_variables(&mut variables, true, &strafe, 1);
		assert!(variables.flag("aim") && variables.flag("isStrafing"));
		assert_eq!(variables.number("StrafeSpeed"), 0.72);
		assert_eq!((variables.number("DeltaX"), variables.number("DeltaY")), (-0.28, 0.96));
		assert!((variables.number("IdleSpeed") - 0.26).abs() < 1e-6);
		apply_aim_variables(&mut variables, false, &StrafeVariables::OFF, 0);
		assert!(!variables.flag("aim") && !variables.flag("isStrafing"));
		assert_eq!(variables.number("StrafeSpeed"), 0.0);
	}

	#[test]
	fn bare_hands_set_an_empty_weapon() {
		let mut variables = AnimationVariables::default();
		apply_aim_variables(&mut variables, true, &StrafeVariables::OFF, 0);
		assert_eq!(
			variables.get("Weapon"),
			Some(&crate::types::VariableValue::Text(String::new()))
		);
	}
}
