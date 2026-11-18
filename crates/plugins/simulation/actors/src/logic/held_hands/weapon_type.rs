//! The weapon type the character's `Weapon` variable names for what the primary hand holds (spec held-items HI1).

use pz_items::inventory::Item;
use pz_items::weapon::SwingKind;

/// The type name of the chainsaw item, which has a stance of its own when both hands hold it.
const CHAINSAW_TYPE_NAME: &str = "Chainsaw";

/// The ten values of `Weapon` (the tenth, the empty text, is `None` where a type is optional).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeaponType {
	Knife,
	OneHanded,
	TwoHanded,
	Heavy,
	Spear,
	Chainsaw,
	Firearm,
	Handgun,
	Throwing,
}

impl WeaponType {
	/// The text the animation's conditions compare against.
	pub fn as_text(self) -> &'static str {
		match self {
			WeaponType::Knife => "knife",
			WeaponType::OneHanded => "1handed",
			WeaponType::TwoHanded => "2handed",
			WeaponType::Heavy => "heavy",
			WeaponType::Spear => "spear",
			WeaponType::Chainsaw => "chainsaw",
			WeaponType::Firearm => "firearm",
			WeaponType::Handgun => "handgun",
			WeaponType::Throwing => "throwing",
		}
	}

	/// Whether `rangedWeapon` reads true: the guns and the thrown items.
	pub fn is_ranged(self) -> bool {
		matches!(self, WeaponType::Firearm | WeaponType::Handgun | WeaponType::Throwing)
	}
}

/// What a hand weapon says that decides its type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeldWeapon {
	pub swing: SwingKind,
	pub two_handed: bool,
	pub ranged: bool,
	pub chainsaw: bool,
}

impl HeldWeapon {
	/// The facts of an item that is a hand weapon; none for any other item.
	pub fn of_item(item: &Item) -> Option<HeldWeapon> {
		let script = item.weapon()?.script;
		Some(HeldWeapon {
			swing: script.swing,
			two_handed: script.two_handed,
			ranged: script.ranged,
			chainsaw: item.type_name() == CHAINSAW_TYPE_NAME,
		})
	}

	/// HI1: the type of this weapon in the primary hand, `in_both_hands` when the same item is in the secondary hand too. A stab, a heavy
	/// swing and a throw give their type in any hands; a gun or a long melee weapon needs both hands for its own stance and is `handgun` or
	/// `1handed` otherwise.
	pub fn weapon_type(
		self,
		in_both_hands: bool,
	) -> WeaponType {
		let both = self.two_handed && in_both_hands;
		match self.swing {
			SwingKind::Stab => return WeaponType::Knife,
			SwingKind::Heavy => return WeaponType::Heavy,
			SwingKind::Throw => return WeaponType::Throwing,
			SwingKind::Spear | SwingKind::Other => {}
		}
		if self.ranged {
			return if both {
				WeaponType::Firearm
			} else {
				WeaponType::Handgun
			};
		}
		match (both, self.swing) {
			(true, SwingKind::Spear) => WeaponType::Spear,
			(true, _) if self.chainsaw => WeaponType::Chainsaw,
			(true, _) => WeaponType::TwoHanded,
			(false, _) => WeaponType::OneHanded,
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	const fn weapon(
		swing: SwingKind,
		two_handed: bool,
		ranged: bool,
	) -> HeldWeapon {
		HeldWeapon {
			swing,
			two_handed,
			ranged,
			chainsaw: false,
		}
	}

	#[test]
	fn a_stab_a_heavy_swing_and_a_throw_name_their_type_in_any_hands() {
		for both in [false, true] {
			assert_eq!(weapon(SwingKind::Stab, false, false).weapon_type(both), WeaponType::Knife);
			assert_eq!(weapon(SwingKind::Heavy, true, false).weapon_type(both), WeaponType::Heavy);
			assert_eq!(
				weapon(SwingKind::Throw, false, true).weapon_type(both),
				WeaponType::Throwing
			);
		}
	}

	#[test]
	fn a_two_handed_weapon_needs_both_hands_for_its_own_stance() {
		let bat = weapon(SwingKind::Other, true, false);
		assert_eq!(bat.weapon_type(true), WeaponType::TwoHanded);
		assert_eq!(bat.weapon_type(false), WeaponType::OneHanded);
		let spear = weapon(SwingKind::Spear, true, false);
		assert_eq!(spear.weapon_type(true), WeaponType::Spear);
		assert_eq!(spear.weapon_type(false), WeaponType::OneHanded);
		let rifle = weapon(SwingKind::Other, true, true);
		assert_eq!(rifle.weapon_type(true), WeaponType::Firearm);
		assert_eq!(rifle.weapon_type(false), WeaponType::Handgun);
		let pistol = weapon(SwingKind::Other, false, true);
		assert_eq!(pistol.weapon_type(false), WeaponType::Handgun);
	}

	#[test]
	fn a_chainsaw_in_both_hands_has_its_own_type() {
		let saw = HeldWeapon {
			chainsaw: true,
			..weapon(SwingKind::Other, true, false)
		};
		assert_eq!(saw.weapon_type(true), WeaponType::Chainsaw);
		assert_eq!(saw.weapon_type(false), WeaponType::OneHanded);
	}

	#[test]
	fn only_the_guns_and_the_thrown_items_are_ranged() {
		let ranged = [WeaponType::Firearm, WeaponType::Handgun, WeaponType::Throwing];
		let melee = [
			WeaponType::Knife,
			WeaponType::OneHanded,
			WeaponType::TwoHanded,
			WeaponType::Heavy,
			WeaponType::Spear,
			WeaponType::Chainsaw,
		];
		assert!(ranged.iter().all(|kind| kind.is_ranged()));
		assert!(melee.iter().all(|kind| !kind.is_ranged()));
	}
}
