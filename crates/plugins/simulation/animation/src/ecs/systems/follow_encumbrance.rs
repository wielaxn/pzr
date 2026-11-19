//! Animation stage: whether the character carries more than it can bear becomes the animation variable `isOverEncumbered` (spec items-containers W7,
//! animation-state AS37). The entries from rest into the run and the sprint read it: an over-encumbered character gets the entry with no start clip.

use pz_actors::Inventory;
use pz_entities::{Query, Res};
use pz_items::inventory::ItemStore;

use crate::ecs::components::animation_variables::AnimationVariables;

/// The variable the animation sets read.
pub const OVER_ENCUMBERED_VARIABLE: &str = "isOverEncumbered";

/// Sets the variable from the weight carried now, before the machine runs.
pub fn follow_encumbrance(
	items: Option<Res<ItemStore>>,
	mut characters: Query<(&Inventory, &mut AnimationVariables)>,
) {
	let Some(items) = items else {
		return;
	};
	for (inventory, variables) in characters.iter() {
		variables.set_flag(OVER_ENCUMBERED_VARIABLE, items.is_over_encumbered(inventory.container));
	}
}
