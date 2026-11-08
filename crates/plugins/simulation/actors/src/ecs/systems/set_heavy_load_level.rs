//! Characters stage: the heavy-load moodle follows the carried weight (spec movement-combat V1).

use pz_entities::{Query, Res};
use pz_items::inventory::ItemStore;

use crate::ecs::components::character::Inventory;
use crate::logic::moodles::Moodles;
use crate::logic::movement::heavy_load_level;

/// Sets every character's heavy-load level from the weight in its inventory against the carrying limit just set.
pub fn set_heavy_load_level(
	items: Res<ItemStore>,
	mut characters: Query<(&Inventory, &mut Moodles)>,
) {
	for (inventory, moodles) in characters.iter() {
		let container = inventory.container;
		let level = heavy_load_level(items.carried_weight(container), items.max_weight(container));
		moodles.set_heavy_load_level(level);
	}
}
