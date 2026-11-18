//! The two hand items of a character, and the weapon type and masks they give (spec held-items HI1, HI5, HI6).

use pz_items::inventory::{ContainerId, Hand, ItemId, ItemStore};

use super::hand_masks::{can_punch, hand_mask};
use super::weapon_type::{HeldWeapon, WeaponType};
use super::{LEFT_HAND_MASK_VARIABLE, RIGHT_HAND_MASK_VARIABLE};
use crate::ecs::components::character_variables::{CharacterVariables, ScriptVariable};

/// What the primary and the secondary hand hold; the same item can be in both.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HandsHeld {
	pub primary: Option<ItemId>,
	pub secondary: Option<ItemId>,
}

impl HandsHeld {
	/// The items in the hands of the character whose inventory this is.
	pub fn of_inventory(
		items: &ItemStore,
		inventory: ContainerId,
	) -> HandsHeld {
		HandsHeld {
			primary: items.hand_item(inventory, Hand::Primary),
			secondary: items.hand_item(inventory, Hand::Secondary),
		}
	}

	/// The item in a hand.
	pub fn item_in(
		self,
		hand: Hand,
	) -> Option<ItemId> {
		match hand {
			Hand::Primary => self.primary,
			Hand::Secondary => self.secondary,
		}
	}

	/// Whether one item fills both hands.
	pub fn in_both_hands(self) -> bool {
		self.primary.is_some() && self.primary == self.secondary
	}

	/// HI1: the weapon type of the hands; only the primary item and the both-hands flag decide it, and none when the primary hand holds no weapon.
	pub fn weapon_type(
		self,
		items: &ItemStore,
	) -> Option<WeaponType> {
		let weapon = HeldWeapon::of_item(items.item(self.primary?))?;
		Some(weapon.weapon_type(self.in_both_hands()))
	}

	/// HI5: the text the hand's mask variable reads: the text a script set on the variable if it set one, else what the hand gives.
	pub fn mask_variable(
		self,
		items: &ItemStore,
		hand: Hand,
		set_by_scripts: &CharacterVariables,
	) -> String {
		let name = match hand {
			Hand::Primary => RIGHT_HAND_MASK_VARIABLE,
			Hand::Secondary => LEFT_HAND_MASK_VARIABLE,
		};
		set_by_scripts
			.get(name)
			.map_or_else(|| hand_mask(items, self, hand), ScriptVariable::as_text)
	}

	/// HI6: whether the hand can punch, which is what `canShoveWPrimary` and `canShoveWSecondary` read.
	pub fn can_punch(
		self,
		items: &ItemStore,
		hand: Hand,
	) -> bool {
		can_punch(items, self.item_in(hand), hand)
	}
}
