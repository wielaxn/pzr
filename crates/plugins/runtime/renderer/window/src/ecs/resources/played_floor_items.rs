//! The items lying on the squares of the game on screen, as the game last said.

use std::sync::Arc;

use pz_render_shared::floor_items::FloorItem;

/// The floor items the pictures of the game draw, and a number that changes when the list does (the scene asks for a new picture then).
#[derive(Debug, Default)]
pub struct PlayedFloorItems {
	items: Arc<Vec<FloorItem>>,
	revision: u64,
}

impl PlayedFloorItems {
	/// Takes the game's list; a list equal to the one held changes nothing.
	pub fn set(
		&mut self,
		items: Vec<FloorItem>,
	) {
		if *self.items != items {
			self.items = Arc::new(items);
			self.revision += 1;
		}
	}

	/// The items, shared with the scene thread.
	pub fn items(&self) -> Arc<Vec<FloorItem>> {
		self.items.clone()
	}

	/// Changes each time the list does.
	pub fn revision(&self) -> u64 {
		self.revision
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn item(x: f64) -> FloorItem {
		FloorItem {
			square: (1, 2, 0),
			full_type: "Base.Axe".to_owned(),
			offset: (x, 0.5),
			height: 0.0,
			turn_degrees: 10.0,
			highlight: None,
		}
	}

	#[test]
	fn the_revision_changes_with_the_list_only() {
		let mut held = PlayedFloorItems::default();
		held.set(vec![item(0.2)]);
		let first = held.revision();
		held.set(vec![item(0.2)]);
		assert_eq!(held.revision(), first);
		held.set(vec![item(0.3)]);
		assert_ne!(held.revision(), first);
	}
}
