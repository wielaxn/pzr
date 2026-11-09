//! The joypad's pan (rule P6 of `spec/render/camera.md`). **Unconfirmed**: a controller cannot be attached to the headless stock client,
//! so this follows the spec's source-only text and nothing in an oracle run checks it.
pub use crate::types::joypad_pan_facts::JoypadPanFacts;

/// P6: the right stick (each axis -1 to 1) is scaled by this many units.
pub const JOYPAD_PAN_REACH: f32 = 1500.0;

/// P6: the pan the pad asks for, or `None` (return to the centre) when it is not aiming with the bumper held and the aim centred.
pub fn joypad_pan_target(facts: &JoypadPanFacts) -> Option<(f32, f32)> {
	let asking = facts.aiming_or_looking && facts.right_bumper_held && facts.aim_centred;
	asking.then_some((facts.stick.0 * JOYPAD_PAN_REACH, facts.stick.1 * JOYPAD_PAN_REACH))
}

#[cfg(test)]
mod tests {
	use super::*;

	fn asking() -> JoypadPanFacts {
		JoypadPanFacts {
			aiming_or_looking: true,
			right_bumper_held: true,
			aim_centred: true,
			stick: (0.5, -1.0),
		}
	}

	#[test]
	fn the_stick_times_fifteen_hundred_is_the_target() {
		assert_eq!(joypad_pan_target(&asking()), Some((750.0, -1500.0)));
	}

	#[test]
	fn without_the_bumper_or_the_aim_the_pan_returns() {
		for facts in [
			JoypadPanFacts {
				right_bumper_held: false,
				..asking()
			},
			JoypadPanFacts {
				aiming_or_looking: false,
				..asking()
			},
			JoypadPanFacts {
				aim_centred: false,
				..asking()
			},
		] {
			assert_eq!(joypad_pan_target(&facts), None);
		}
	}
}
