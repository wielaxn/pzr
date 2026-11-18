//! Animation stage: what the hands hold becomes animation variables (spec held-items HI1, HI5, HI6): the weapon type and its ranged flag, the
//! two hand masks and the two flags of whether a hand can punch, which choose the stance nodes and the arm layers.

use pz_actors::logic::held_hands::{
	CAN_SHOVE_PRIMARY_VARIABLE, CAN_SHOVE_SECONDARY_VARIABLE, HandsHeld, LEFT_HAND_MASK_VARIABLE,
	RANGED_WEAPON_VARIABLE, RIGHT_HAND_MASK_VARIABLE, WEAPON_VARIABLE,
};
use pz_actors::{CharacterVariables, Inventory};
use pz_entities::{Query, Res};
use pz_items::inventory::{Hand, ItemStore};

use crate::ecs::components::animation_variables::AnimationVariables;

/// Copies the weapon type the Lua and the hand events wrote (`Weapon`, `rangedWeapon`: an action can override them, so they are not worked out
/// again from the hands here) and works out the masks and the punch flags from the items in the hands now.
pub fn follow_held_hands(
	items: Option<Res<ItemStore>>,
	mut characters: Query<(&Inventory, Option<&CharacterVariables>, &mut AnimationVariables)>,
) {
	let Some(items) = items else {
		return;
	};
	let nothing_set = CharacterVariables::default();
	for (inventory, script, variables) in characters.iter() {
		let script = script.unwrap_or(&nothing_set);
		let hands = HandsHeld::of_inventory(&items, inventory.container);
		variables.set_text(WEAPON_VARIABLE, &script.text(WEAPON_VARIABLE));
		variables.set_flag(RANGED_WEAPON_VARIABLE, script.flag(RANGED_WEAPON_VARIABLE));
		variables.set_text(
			RIGHT_HAND_MASK_VARIABLE,
			&hands.mask_variable(&items, Hand::Primary, script),
		);
		variables.set_text(
			LEFT_HAND_MASK_VARIABLE,
			&hands.mask_variable(&items, Hand::Secondary, script),
		);
		variables.set_flag(CAN_SHOVE_PRIMARY_VARIABLE, hands.can_punch(&items, Hand::Primary));
		variables.set_flag(CAN_SHOVE_SECONDARY_VARIABLE, hands.can_punch(&items, Hand::Secondary));
	}
}
