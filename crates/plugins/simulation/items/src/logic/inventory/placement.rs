//! Where a container is: its bag, its outermost container, whether it lies in a character's inventory (CO10).

use super::container::Holder;
use super::ids::{ContainerId, ItemId};
use super::store::ItemStore;

/// CO10: the limit of how many bags up `isInside` and `isInCharacterInventory` look.
pub const CHAIN_LEVELS: usize = 16;

impl ItemStore {
	/// `getContainingItem`: the bag whose inner container this is.
	pub fn containing_item(
		&self,
		container: ContainerId,
	) -> Option<ItemId> {
		match self.container(container).holder() {
			Holder::Item(bag) => Some(*bag),
			_ => None,
		}
	}

	/// The container the bag of this container lies in, one step up the chain.
	fn container_of_bag(
		&self,
		container: ContainerId,
	) -> Option<ContainerId> {
		self.item(self.containing_item(container)?).container()
	}

	/// `getOutermostContainer`: follows the chain of bags up to the container that is not inside an item (or inside a bag that lies nowhere).
	pub fn outermost_container(
		&self,
		container: ContainerId,
	) -> ContainerId {
		let mut here = container;
		while let Some(outer) = self.container_of_bag(here) {
			here = outer;
		}
		here
	}

	/// `getOutermostContainer` of an item: the outermost container of the one that holds it.
	pub fn outermost_container_of_item(
		&self,
		item: ItemId,
	) -> Option<ContainerId> {
		Some(self.outermost_container(self.item(item).container()?))
	}

	/// `isInPlayerInventory`: the item lies in a character's own inventory, or in a bag inside it.
	pub fn is_in_any_character_inventory(
		&self,
		item: ItemId,
	) -> bool {
		self.outermost_container_of_item(item)
			.is_some_and(|outermost| self.character_inventories().contains(&outermost))
	}

	/// `isInCharacterInventory`: the container is the character's inventory or a bag inside it, up to [`CHAIN_LEVELS`] bags deep.
	pub fn is_in_inventory(
		&self,
		container: ContainerId,
		inventory: ContainerId,
	) -> bool {
		let mut here = container;
		for _ in 0..=CHAIN_LEVELS {
			if here == inventory {
				return true;
			}
			match self.container_of_bag(here) {
				Some(outer) => here = outer,
				None => return false,
			}
		}
		false
	}

	/// `isInside`: the item is the bag whose inner container this is, or a bag higher up the chain (up to [`CHAIN_LEVELS`] levels).
	/// An item that merely lies in this container is not inside it.
	pub fn is_inside(
		&self,
		container: ContainerId,
		item: ItemId,
	) -> bool {
		let mut here = container;
		for _ in 0..CHAIN_LEVELS {
			match self.containing_item(here) {
				Some(bag) if bag == item => return true,
				Some(_) => {}
				None => return false,
			}
			match self.container_of_bag(here) {
				Some(outer) => here = outer,
				None => return false,
			}
		}
		false
	}

	/// `containsRecursive`: the item lies in this container or in a bag inside it, at any depth.
	pub fn contains_recursive(
		&self,
		container: ContainerId,
		item: ItemId,
	) -> bool {
		self.container(container).lists(item)
			|| self
				.container(container)
				.items()
				.iter()
				.filter_map(|&held| self.item(held).inner_container())
				.any(|inner| self.contains_recursive(inner, item))
	}
}
