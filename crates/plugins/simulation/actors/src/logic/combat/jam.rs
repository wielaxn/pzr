//! The jam chance of a firearm (spec movement-combat F1, measured: 49 cases of 4,000 draws).

/// F1: chance is in percent.
const PERCENT: f32 = 100.0;
/// F1: a clumsy shooter (low Aiming and Strength) adds this many percent when not racking.
const CLUMSY_SHOOTER_BONUS: f32 = 0.5;
/// F1: the worn-out term divides the missing condition by this times the share of condition left.
const WEAR_DIVISOR: f32 = 8.0;
/// F1: clumsy means Aiming below 3 and Strength below 5 ...
const CLUMSY_AIMING_LOW: u8 = 3;
const CLUMSY_STRENGTH_HIGH: u8 = 5;
/// ... or Aiming below 5 and Strength below 3.
const CLUMSY_AIMING_HIGH: u8 = 5;
const CLUMSY_STRENGTH_LOW: u8 = 3;

/// What the jam chance reads.
#[derive(Debug, Clone, Copy)]
pub struct JamInputs {
	/// The weapon script's `JamGunChance`.
	pub script_chance: f32,
	/// The sandbox `FirearmJamMultiplier`.
	pub sandbox_multiplier: f32,
	pub condition: i32,
	pub condition_max: i32,
	/// Whether the check is the one made while racking the slide.
	pub racking: bool,
	/// Whether the weapon ejects its round by hand.
	pub ejects_by_hand: bool,
	pub aiming_level: u8,
	pub strength_level: u8,
}

/// F1: whether the shooter is clumsy enough to add the bonus.
fn is_clumsy(
	aiming: u8,
	strength: u8,
) -> bool {
	(aiming < CLUMSY_AIMING_LOW && strength < CLUMSY_STRENGTH_HIGH)
		|| (aiming < CLUMSY_AIMING_HIGH && strength < CLUMSY_STRENGTH_LOW)
}

/// F1: the probability (0 to 1) that one check jams the weapon. A weapon whose script chance is 0 never jams.
pub fn jam_probability(inputs: &JamInputs) -> f32 {
	let base = inputs.script_chance * inputs.sandbox_multiplier;
	if base == 0.0 {
		return 0.0;
	}
	let clumsy = !inputs.racking
		&& !inputs.ejects_by_hand
		&& is_clumsy(inputs.aiming_level, inputs.strength_level);
	let limp = if clumsy {
		CLUMSY_SHOOTER_BONUS
	} else {
		0.0
	};
	let max = inputs.condition_max as f32;
	let now = inputs.condition as f32;
	let wear = (max - now) / (WEAR_DIVISOR * now / max);
	((base + limp + wear) / PERCENT).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
	use super::*;

	fn pistol(
		condition: i32,
		racking: bool,
	) -> JamInputs {
		JamInputs {
			script_chance: 1.0,
			sandbox_multiplier: 1.0,
			condition,
			condition_max: 10,
			racking,
			ejects_by_hand: false,
			aiming_level: 4,
			strength_level: 5,
		}
	}

	// Spec F1: a pistol at full condition jams 1 percent of the time, at condition 1 of 10 while racking 12.25 percent.
	#[test]
	fn a_pistol_jams_one_percent_at_full_condition_and_12_25_percent_nearly_broken() {
		assert!((jam_probability(&pistol(10, true)) - 0.01).abs() < 1e-6);
		assert!((jam_probability(&pistol(1, true)) - 0.1225).abs() < 1e-5);
	}

	#[test]
	fn a_weapon_with_no_jam_chance_never_jams() {
		let revolver = JamInputs {
			script_chance: 0.0,
			..pistol(1, false)
		};
		assert_eq!(jam_probability(&revolver), 0.0);
	}

	#[test]
	fn the_sandbox_multiplier_scales_the_base_chance() {
		let tripled = JamInputs {
			sandbox_multiplier: 3.0,
			..pistol(6, true)
		};
		let expected = (3.0 + 4.0 / (8.0 * 0.6)) / 100.0;
		assert!((jam_probability(&tripled) - expected).abs() < 1e-5);
	}

	#[test]
	fn a_clumsy_shooter_adds_half_a_percent_unless_racking() {
		let clumsy = JamInputs {
			aiming_level: 0,
			strength_level: 0,
			..pistol(10, false)
		};
		assert!((jam_probability(&clumsy) - 0.015).abs() < 1e-6);
		let racking = JamInputs {
			racking: true,
			..clumsy
		};
		assert!((jam_probability(&racking) - 0.01).abs() < 1e-6);
	}
}
