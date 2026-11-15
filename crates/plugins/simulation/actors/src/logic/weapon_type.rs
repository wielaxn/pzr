//! The weapon type the character's `Weapon` variable names for what the hands hold (spec player-inventory PN2, timed-actions TA12).

/// The variable the weapon type is written to.
pub const WEAPON_VARIABLE: &str = "Weapon";

/// What one hand holds, as far as the weapon type cares.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HeldWeapon {
	/// The item is a hand weapon.
	pub is_weapon: bool,
	/// The item is a two-handed weapon.
	pub two_handed: bool,
}

/// The weapon type of the hands, from what the primary hand holds: `2handed` for a two-handed weapon held in both hands, `1handed` for any other
/// weapon (a two-handed bat in the primary hand alone reads `1handed`), and none (the variable is cleared) when the primary hand holds no weapon.
/// Measured: a bat in the primary hand, a hammer with a knife in the other hand, a two-handed axe in both hands, empty hands. A weapon in the
/// secondary hand alone and the ranged types are not measured (spec/QUESTIONS.md).
pub fn weapon_type(
	primary: HeldWeapon,
	in_both_hands: bool,
) -> Option<&'static str> {
	match (primary.is_weapon, primary.two_handed && in_both_hands) {
		(false, _) => None,
		(true, false) => Some("1handed"),
		(true, true) => Some("2handed"),
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	const BAT: HeldWeapon = HeldWeapon {
		is_weapon: true,
		two_handed: false,
	};
	const AXE: HeldWeapon = HeldWeapon {
		is_weapon: true,
		two_handed: true,
	};
	const NOTHING: HeldWeapon = HeldWeapon {
		is_weapon: false,
		two_handed: false,
	};

	#[test]
	fn the_primary_hand_names_the_type_and_a_two_hander_needs_both_hands() {
		assert_eq!(weapon_type(BAT, false), Some("1handed"));
		assert_eq!(weapon_type(AXE, true), Some("2handed"));
		assert_eq!(weapon_type(AXE, false), Some("1handed"));
		assert_eq!(weapon_type(NOTHING, true), None);
	}
}
