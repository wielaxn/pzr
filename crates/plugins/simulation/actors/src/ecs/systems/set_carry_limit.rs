//! Characters stage: the most weight each character can carry now (spec body-skills S1).

use pz_entities::{Query, ResMut};
use pz_items::inventory::ItemStore;

use crate::ecs::components::character::{CarryState, Inventory};
use crate::ecs::components::skills::Skills;
use crate::logic::carrying::max_carry_weight;
use crate::logic::perks::Perk;

/// Sets the carrying limit of every inventory from the owner's Strength and the weight the moodles took off at the previous update.
pub fn set_carry_limit(
	mut items: ResMut<ItemStore>,
	mut characters: Query<(&Skills, &CarryState, &Inventory)>,
) {
	for (skills, carry, inventory) in characters.iter() {
		let max_weight = max_carry_weight(
			skills.level(Perk::Strength),
			carry.last_moodle_reduction,
			carry.carry_factor,
		);
		items.set_character_max_weight(inventory.container, max_weight as f32);
	}
}
