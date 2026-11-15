//! What the worn clothes of a character defend at a part of the body (spec: sim/clothing.md D1 to D4).

use super::ids::ContainerId;
use super::store::ItemStore;
use crate::logic::clothing_cover::{DefenseKind, layered_defense};

impl ItemStore {
	/// D1, D3, D4: the sum over the worn items of their defense at the part, at most 100. A broken item (condition 0) gives none.
	// pzr:dev D480 holes and patches are not kept on items, so every covered part gives the item's script defense whatever was torn or mended
	pub fn worn_defense(
		&self,
		inventory: ContainerId,
		kind: DefenseKind,
		part: usize,
	) -> f32 {
		let layers = self
			.worn_entries(inventory)
			.iter()
			.map(|worn| self.item(worn.item))
			.filter(|item| !item.condition().is_broken())
			.map(|item| item.facts().cover().defense_at(kind, part));
		layered_defense(layers)
	}
}
