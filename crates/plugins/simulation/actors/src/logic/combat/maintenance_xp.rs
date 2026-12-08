//! The Maintenance experience a melee hit earns the attacker's weapon check (spec `sim/weapon-wear.md` WW8; measured on the stock, `sim/weapon-melee.md`
//! "Measured on the stock: the experience and the events of a hit").

/// spec: weapon.wear.xp.001: a hit earns the experience one time in this many.
const AWARD_ONE_IN: f64 = 2.0;
/// spec: weapon.wear.xp.001: a two-handed weapon held in one hand skips the award one time in this many.
const SKIP_ONE_IN: f64 = 3.0;
/// spec: weapon.wear.xp.001: the amount before the boost of the skill.
const RAW_AMOUNT: f32 = 2.0;
/// spec: weapon.wear.xp.001: a weapon that is checked for wear less often than one time in this many earns proportionally less.
const FULL_AMOUNT_UP_TO_ONE_IN: f32 = 10.0;

/// What decides whether one hit of a swing earns Maintenance experience.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaintenanceInputs {
	/// The weapon script's `ConditionLowerChanceOneIn`.
	pub condition_lower_chance_one_in: i32,
	/// The weapon script carries the tag `nomaintenancexp`.
	pub no_maintenance_xp: bool,
	/// A two-handed weapon in one hand.
	pub two_handed_in_one_hand: bool,
}

/// The two draws in `[0, 1)` of the award.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaintenanceDraws {
	pub skip: f64,
	pub award: f64,
}

/// WW8: the amount of Maintenance experience a hit of a swing earns before the boost, or `None`: a weapon with the tag earns none, a two-handed weapon in one
/// hand skips with chance 1 in 3, and the award itself comes with chance 1 in 2; the amount is 2, less for a weapon checked for wear less often than one time in
/// 10 (`2 x 10 / ConditionLowerChanceOneIn`).
pub fn maintenance_experience(
	inputs: &MaintenanceInputs,
	draws: MaintenanceDraws,
) -> Option<f32> {
	if inputs.no_maintenance_xp {
		return None;
	}
	if inputs.two_handed_in_one_hand && draws.skip < 1.0 / SKIP_ONE_IN {
		return None;
	}
	if draws.award >= 1.0 / AWARD_ONE_IN {
		return None;
	}
	let one_in = inputs.condition_lower_chance_one_in.max(1) as f32;
	Some(RAW_AMOUNT * (FULL_AMOUNT_UP_TO_ONE_IN / one_in).min(1.0))
}

#[cfg(test)]
mod tests {
	use super::*;

	fn bat() -> MaintenanceInputs {
		MaintenanceInputs {
			condition_lower_chance_one_in: 20,
			no_maintenance_xp: false,
			two_handed_in_one_hand: false,
		}
	}

	fn drawn(award: f64) -> MaintenanceDraws {
		MaintenanceDraws {
			skip: 0.9,
			award,
		}
	}

	// Measured on the stock (the amounts after the skill's untrained boost of 0.25): bat 0.25, axe 0.1429, machete 0.2, hammer 0.1667, knife and spear 0.5.
	#[test]
	fn the_amount_falls_with_the_chance_of_wear_above_one_in_ten() {
		let amount = |one_in| {
			let inputs = MaintenanceInputs {
				condition_lower_chance_one_in: one_in,
				..bat()
			};
			maintenance_experience(&inputs, drawn(0.0)).expect("an award") * 0.25
		};
		let near = |got: f32, expected: f32| assert!((got - expected).abs() < 1e-4, "{got} against {expected}");
		near(amount(20), 0.25);
		near(amount(35), 0.1429);
		near(amount(25), 0.2);
		near(amount(30), 0.1667);
		near(amount(2), 0.5);
		near(amount(10), 0.5);
	}

	// Measured: 60 of 120 hits earned it.
	#[test]
	fn half_of_the_hits_earn_it() {
		let earned = (0..1000)
			.filter(|step| maintenance_experience(&bat(), drawn(f64::from(*step) / 1000.0)).is_some())
			.count();
		assert_eq!(earned, 500);
	}

	// Measured: the plank (tag `nomaintenancexp`) earned none in 20 swings.
	#[test]
	fn a_weapon_with_the_tag_earns_none() {
		let plank = MaintenanceInputs {
			no_maintenance_xp: true,
			..bat()
		};
		assert_eq!(maintenance_experience(&plank, drawn(0.0)), None);
	}

	// spec WW8 (source only): a two-handed weapon in one hand skips with chance 1 in 3.
	#[test]
	fn a_two_handed_weapon_in_one_hand_skips_one_time_in_three() {
		let one_handed = MaintenanceInputs {
			two_handed_in_one_hand: true,
			..bat()
		};
		let skipped = MaintenanceDraws {
			skip: 0.2,
			award: 0.0,
		};
		assert_eq!(maintenance_experience(&one_handed, skipped), None);
		assert!(maintenance_experience(&one_handed, drawn(0.0)).is_some());
	}
}
