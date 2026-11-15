//! Weight reads: contents (W2), unequipped (W3), equipped (W4), hotbar (W5) and what a character carries (W6, W7).

use super::container::Holder;
use super::ids::{ContainerId, ItemId};
use super::store::ItemStore;
use crate::logic::weights;

impl ItemStore {
	/// W2 `getContentsWeight` of an item: a bag's items added in order (unequipped weights), an item with a fluid
	/// container its fluid amount, otherwise 0.
	pub fn contents_weight(
		&self,
		item: ItemId,
	) -> f32 {
		let item = self.item(item);
		if let Some(inner) = item.inner_container() {
			return self.container_contents_weight(inner);
		}
		item.fluid_container().map_or(0.0, |fluid| fluid.peek_amount())
	}

	/// W2 `getContentsWeight` of a container: the unequipped weights of its items, added in list order from 0.
	pub fn container_contents_weight(
		&self,
		container: ContainerId,
	) -> f32 {
		self.container(container)
			.items()
			.iter()
			.fold(0.0, |total, &held| total + self.unequipped_weight(held))
	}

	/// W3 `getUnequippedWeight`: the item's own weight plus what it holds.
	pub fn unequipped_weight(
		&self,
		item: ItemId,
	) -> f32 {
		weights::unequipped_weight(self.item(item).actual_weight(), self.contents_weight(item))
	}

	/// W4 `getEquippedWeight`: the weight while held in a hand or worn. A bag counts its contents reduced by its
	/// weight reduction.
	pub fn equipped_weight(
		&self,
		item: ItemId,
	) -> f32 {
		let actual = self.item(item).actual_weight();
		let contents = self.contents_weight(item);
		match self.item(item).inner_container() {
			Some(inner) => {
				let reduction = self.container(inner).weight_reduction();
				weights::equipped_bag_weight(actual, contents, reduction, self.tunables())
			}
			None => weights::equipped_weight(actual, contents, self.tunables()),
		}
	}

	/// W5 `getHotbarEquippedWeight`: the weight while attached to a hotbar slot.
	pub fn hotbar_equipped_weight(
		&self,
		item: ItemId,
	) -> f32 {
		weights::hotbar_weight(self.item(item).actual_weight(), self.contents_weight(item))
	}

	/// Whether a character holds the item in a hand or wears it, wherever the item is in the store (`isEquipped`): a worn item that left the
	/// inventory is still worn (W4).
	pub fn is_equipped(
		&self,
		item: ItemId,
	) -> bool {
		self.character_inventories().iter().any(|&inventory| {
			match self.container(inventory).holder() {
				Holder::Character(carrying) => carrying.has_equipped(item),
				_ => false,
			}
		})
	}

	/// Whether the item is held in a hand by the character whose inventory holds it.
	pub fn is_held(
		&self,
		item: ItemId,
	) -> bool {
		self.carrying_of_item(item).is_some_and(|carrying| carrying.is_held(item))
	}

	fn carrying_of_item(
		&self,
		item: ItemId,
	) -> Option<&super::container::Carrying> {
		let container = self.item(item).container()?;
		match self.container(container).holder() {
			Holder::Character(carrying) => Some(carrying),
			_ => None,
		}
	}

	/// W6 `getCapacityWeight`: for a character's inventory the carried weight, for any other container its contents
	/// weight.
	pub fn capacity_weight(
		&self,
		container: ContainerId,
	) -> f32 {
		match self.container(container).holder() {
			Holder::Character(_) => self.carried_weight(container),
			_ => self.container_contents_weight(container),
		}
	}

	/// W6: the sum, in inventory order, of the equipped weight of each held or worn item, the hotbar weight of each item in a hotbar slot
	/// and the unequipped weight of the others. Items inside a bag count through the bag's weight only.
	pub fn carried_weight(
		&self,
		inventory: ContainerId,
	) -> f32 {
		self.container(inventory)
			.items()
			.iter()
			.fold(0.0, |total, &item| total + self.weight_as_carried(item))
	}

	fn weight_as_carried(
		&self,
		item: ItemId,
	) -> f32 {
		if self.is_equipped(item) {
			self.equipped_weight(item)
		} else if self.item(item).fields().is_in_hotbar_slot() {
			self.hotbar_equipped_weight(item)
		} else {
			self.unequipped_weight(item)
		}
	}

	/// `getInventoryWeight` of a bag: the weight of its items, equipped weights when the bag itself is held or worn.
	pub fn bag_inventory_weight(
		&self,
		bag: ItemId,
	) -> f32 {
		let Some(inner) = self.item(bag).inner_container() else {
			return 0.0;
		};
		let bag_is_equipped = self.is_equipped(bag);
		self.container(inner).items().iter().fold(0.0, |total, &item| {
			let weight = if bag_is_equipped {
				self.equipped_weight(item)
			} else {
				self.unequipped_weight(item)
			};
			total + weight
		})
	}

	/// `getMaxWeight` of a container: the character's maximum for their inventory, else the capacity.
	pub fn max_weight(
		&self,
		container: ContainerId,
	) -> f32 {
		match self.container(container).holder() {
			Holder::Character(carrying) => carrying.max_weight,
			_ => self.container_capacity(container) as f32,
		}
	}

	/// W7 `isOverEncumbered`: carried weight over the maximum is more than 1.
	pub fn is_over_encumbered(
		&self,
		inventory: ContainerId,
	) -> bool {
		self.capacity_weight(inventory) / self.max_weight(inventory) > 1.0
	}
}
