//! What it takes to aim.

/// What it takes for the aim input to put the player in the aim stance. The stock's aim stretches were measured bare-handed with the aim key
/// held, so by default nothing but the input is needed; a rule found later (a weapon in hand, say) is set here without changing the systems.
/// The host sets it from the settings.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AimRules {
	/// The aim input only counts while a weapon is held (`PlayerAim::armed`).
	pub needs_a_weapon: bool,
}

impl AimRules {
	/// Whether the player aims for this aim input.
	pub fn aims(
		&self,
		held: bool,
		armed: bool,
	) -> bool {
		held && (armed || !self.needs_a_weapon)
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_aim_input_is_enough_by_default() {
		let rules = AimRules::default();
		assert!(rules.aims(true, false) && rules.aims(true, true));
		assert!(!rules.aims(false, true));
	}

	#[test]
	fn a_weapon_can_be_asked_for() {
		let rules = AimRules {
			needs_a_weapon: true,
		};
		assert!(!rules.aims(true, false) && rules.aims(true, true) && !rules.aims(false, true));
	}
}
