//! What a landed attack of a zombie reads of the victim's items: the worn defence and the weapon level in the primary hand (spec
//! player-danger DG4, DG6).

use pz_items::clothing_cover::DefenseKind;
use pz_items::inventory::ItemStore;

use crate::ecs::calls::combat::{Fighter, held_weapon_level};
use crate::ecs::components::character::Inventory;
use crate::logic::body_parts::BodyPart;
use crate::logic::zombie_attack::defence::{BodyDefense, Defense};

/// DG6, clothing D1 to D4: the defence of the worn clothes at every part, for bites and for scratches.
pub fn worn_body_defense(
	items: &ItemStore,
	inventory: Inventory,
) -> BodyDefense {
	let mut body = BodyDefense::naked();
	for part in BodyPart::ALL {
		body.0[part.index()] = Defense {
			bite: items.worn_defense(inventory.container, DefenseKind::Bite, part.index()),
			scratch: items.worn_defense(inventory.container, DefenseKind::Scratch, part.index()),
		};
	}
	body
}

/// DG4: the weapon level of the item in the primary hand; `None` for bare hands or an item that is no weapon.
pub fn weapon_level_in_hand(
	items: &ItemStore,
	fighter: &Fighter<'_>,
) -> Option<u8> {
	held_weapon_level(items, fighter).ok()
}
