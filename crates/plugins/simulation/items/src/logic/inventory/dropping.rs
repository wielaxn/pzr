//! Dropping items from a character onto the floor of a square: the hand items (CE5) and an item a worn change left without room (CE3).
//! Spec: sim/inventory-engine.md CE3, CE5; sim/player-inventory.md PN4 to PN6.

use super::character::CharacterTraits;
use super::floor::FloorSquare;
use super::hands::HandChange;
use super::ids::{ContainerId, ItemId};
use super::store::ItemStore;
use crate::logic::room;

/// What a drop from the hands did: the hand changes (their events fire first), then the item lies on the floor.
#[derive(Debug, Clone, PartialEq)]
pub struct HandDrop {
	pub item: ItemId,
	pub hand_changes: Vec<HandChange>,
}

impl ItemStore {
	/// `dropPrimaryHandItem`, `dropSecondaryHandItem`, `dropHeavyItems` (CE5): the item leaves the hands (both when it is in both) and the
	/// inventory and lies on the floor of the square, made at world age `drop_time`.
	pub fn drop_from_hands(
		&mut self,
		inventory: ContainerId,
		item: ItemId,
		square: FloorSquare,
		drop_time: f64,
	) -> HandDrop {
		let hand_changes = self.remove_from_hands(inventory, item);
		self.place_on_floor(square, item, drop_time);
		HandDrop {
			item,
			hand_changes,
		}
	}

	/// CE3: an item that left the worn list and is still in the character's inventory stays there when the inventory has room for it and
	/// otherwise leaves it and lies on the floor of the square. Returns the items dropped. An item that is not in the inventory stays where it is.
	pub fn drop_what_has_no_room(
		&mut self,
		inventory: ContainerId,
		left_the_worn_list: &[ItemId],
		square: FloorSquare,
		drop_time: f64,
	) -> Vec<ItemId> {
		let mut dropped = Vec::new();
		// pzr:dev D288 room is tested as the rest of the inventory plus the item against the capacity; an item outside the inventory stays put
		for &item in left_the_worn_list {
			if self.container(inventory).lists(item)
				&& !self.inventory_has_room_for(inventory, item)
			{
				self.place_on_floor(square, item, drop_time);
				dropped.push(item);
			}
		}
		dropped
	}

	/// Whether the character's inventory would hold the item if it were put in now: the weight of the rest plus the item's own weight fits
	/// the capacity (R1).
	fn inventory_has_room_for(
		&self,
		inventory: ContainerId,
		item: ItemId,
	) -> bool {
		let weight = self.unequipped_weight(item);
		let rest = self.capacity_weight(inventory) - weight;
		let capacity = self.container_effective_capacity(inventory, &CharacterTraits::default());
		room::fits(rest, weight, capacity)
	}
}
