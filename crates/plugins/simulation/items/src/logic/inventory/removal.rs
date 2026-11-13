//! Taking items out of a container (CO4, CO5): by item, and everything.

use super::hands::HandChange;
use super::ids::{ContainerId, ItemId};
use super::store::ItemStore;

impl ItemStore {
	/// `DoRemoveItem` (CO4): takes the item out of this container's list and clears its link. An item the list does not hold stays as it is.
	/// Returns whether the item was listed.
	pub fn remove_listed(
		&mut self,
		container: ContainerId,
		item: ItemId,
	) -> bool {
		if !self.container(container).lists(item) {
			return false;
		}
		let list = self.container_mut(container);
		list.items.retain(|&held| held != item);
		list.mark_changed();
		self.item_mut(item).container = None;
		true
	}

	/// `Remove(item)` (CO4): [`ItemStore::remove_listed`], and on a character's own inventory every hand that holds the item lets go of it
	/// (the hand changes come back so their events can fire). A worn item stays worn.
	pub fn remove_and_release_hands(
		&mut self,
		container: ContainerId,
		item: ItemId,
	) -> Vec<HandChange> {
		if self.remove_listed(container, item) {
			self.remove_from_hands(container, item)
		} else {
			Vec::new()
		}
	}

	/// `clear`, `removeAllItems` (CO5): empties the list; every item that was in it has no container afterwards.
	pub fn remove_all_items(
		&mut self,
		container: ContainerId,
	) {
		let gone = std::mem::take(&mut self.container_mut(container).items);
		self.container_mut(container).mark_changed();
		for item in gone {
			self.item_mut(item).container = None;
		}
	}
}
