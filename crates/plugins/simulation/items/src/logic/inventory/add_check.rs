//! Whether `AddItem(item)` may go ahead (CO1): the two refusals the call has. Nothing else is checked: no room, weight, accept rule or type
//! (items-containers R6); the callers check those first.

use super::container::Holder;
use super::ids::{ContainerId, ItemId};
use super::store::ItemStore;

/// What `AddItem(item)` does with an item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddCheck {
	/// The item goes in (leaving the container it is in, if any).
	Allowed,
	/// The container already holds an item with this id: the call gives that item back and changes nothing.
	AlreadyHeld(ItemId),
	/// The item holds the container (directly or higher up the chain of bags): the call gives nothing back and changes nothing.
	HoldsTheContainer,
}

impl ItemStore {
	/// CO1: what adding `item` to `container` would do.
	pub fn check_add(
		&self,
		container: ContainerId,
		item: ItemId,
	) -> AddCheck {
		if let Some(held) = self.held_with_same_id(container, item) {
			return AddCheck::AlreadyHeld(held);
		}
		if self.item_holds_container(item, container) {
			return AddCheck::HoldsTheContainer;
		}
		AddCheck::Allowed
	}

	/// The item of the container that has the id of `item`.
	fn held_with_same_id(
		&self,
		container: ContainerId,
		item: ItemId,
	) -> Option<ItemId> {
		let game_id = self.item(item).game_id();
		self.container(container)
			.items()
			.iter()
			.copied()
			.find(|&held| self.item(held).game_id() == game_id)
	}

	/// Whether the container is the inner container of `item` or of a bag inside `item`, at any depth.
	fn item_holds_container(
		&self,
		item: ItemId,
		container: ContainerId,
	) -> bool {
		let mut here = container;
		for _ in 0..=self.container_count() {
			let Holder::Item(bag) = *self.container(here).holder() else {
				return false;
			};
			if bag == item {
				return true;
			}
			match self.item(bag).container() {
				Some(outer) => here = outer,
				None => return false,
			}
		}
		false
	}
}
