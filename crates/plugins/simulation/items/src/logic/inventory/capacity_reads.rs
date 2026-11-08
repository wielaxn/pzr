//! Capacity and room reads on containers and bags (C1 to C3, R1 to R7).

use super::acceptor::ItemAcceptor;
use super::character::CharacterTraits;
use super::container::Holder;
use super::ids::{ContainerId, ItemId};
use super::store::ItemStore;
use crate::logic::capacity::{self, Placement};
use crate::logic::room;

impl ItemStore {
	/// C1 `getCapacity` of a container: the set capacity limited above (100 free, 50 inside an item).
	pub fn container_capacity(
		&self,
		container: ContainerId,
	) -> i32 {
		let container = self.container(container);
		let placement = match container.holder() {
			Holder::Item(_) => Placement::InsideItem,
			_ => Placement::Free,
		};
		capacity::stored_capacity(container.set_capacity, placement)
	}

	/// C2 `getCapacity` of a bag item: its container's capacity limited by the bag's own weight. `None` for an item
	/// with no container.
	pub fn item_capacity(
		&self,
		bag: ItemId,
	) -> Option<i32> {
		let inner = self.item(bag).inner_container()?;
		let weight = self.item(bag).actual_weight();
		Some(capacity::bag_item_capacity(self.container_capacity(inner), weight))
	}

	/// C3 `getEffectiveCapacity` of a container: the capacity with the asking character's trait applied, except for a
	/// character's own inventory.
	pub fn container_effective_capacity(
		&self,
		container: ContainerId,
		character: &CharacterTraits,
	) -> i32 {
		let capacity = self.container_capacity(container);
		match self.container(container).holder() {
			Holder::Character(_) => capacity,
			_ => capacity::capacity_for_trait(capacity, character.capacity_trait()),
		}
	}

	/// C3 `getEffectiveCapacity` of a bag item: the container's effective capacity limited again by the bag's weight.
	pub fn item_effective_capacity(
		&self,
		bag: ItemId,
		character: &CharacterTraits,
	) -> Option<i32> {
		let inner = self.item(bag).inner_container()?;
		let weight = self.item(bag).actual_weight();
		let effective = self.container_effective_capacity(inner, character);
		Some(capacity::bag_item_capacity(effective, weight))
	}

	/// R2 `getFreeCapacity`.
	pub fn free_capacity(
		&self,
		container: ContainerId,
		character: &CharacterTraits,
	) -> f32 {
		room::free_capacity(
			self.container_effective_capacity(container, character),
			self.capacity_weight(container),
		)
	}

	/// R2 `isFull`.
	pub fn is_full(
		&self,
		container: ContainerId,
		character: &CharacterTraits,
	) -> bool {
		room::is_full(
			self.container_effective_capacity(container, character),
			self.capacity_weight(container),
		)
	}

	/// R7 `isItemAllowed`: a container whose bag names an accept function takes the item only when it says yes.
	pub fn is_item_allowed(
		&self,
		container: ContainerId,
		item: ItemId,
		acceptor: &dyn ItemAcceptor,
	) -> bool {
		let Holder::Item(bag) = self.container(container).holder() else {
			return true;
		};
		match self.item(*bag).accept_function() {
			Some(function) => acceptor.accepts(function, self.item(*bag), self.item(item)),
			None => true,
		}
	}

	/// R1, R4, R5, R7 `hasRoomFor(character, item)`.
	pub fn has_room_for_item(
		&self,
		container: ContainerId,
		character: &CharacterTraits,
		item: ItemId,
		acceptor: &dyn ItemAcceptor,
	) -> bool {
		if !self.is_item_allowed(container, item, acceptor) {
			return false;
		}
		self.has_room(container, character, self.unequipped_weight(item), Some(item))
	}

	/// R1, R5 `hasRoomFor(character, weight)`: the held-bag rule R4 needs an item and does not apply.
	pub fn has_room_for_weight(
		&self,
		container: ContainerId,
		character: &CharacterTraits,
		weight: f32,
	) -> bool {
		self.has_room(container, character, weight, None)
	}

	fn has_room(
		&self,
		container: ContainerId,
		character: &CharacterTraits,
		weight: f32,
		candidate: Option<ItemId>,
	) -> bool {
		if let Holder::Item(bag) = *self.container(container).holder() {
			if room::exceeds_max_item_size(self.item(bag).max_item_size(), weight) {
				return false;
			}
			if let Some(candidate) = candidate
				&& !self.held_bag_carrier_has_room(bag, candidate, weight, character)
			{
				return false;
			}
		}
		let held_weight = self.capacity_weight(container);
		room::fits(held_weight, weight, self.container_effective_capacity(container, character))
	}

	/// R4: a bag held in a hand also needs the carrier's own inventory to have room, unless the candidate is already
	/// in that inventory. A worn bag has no such rule.
	fn held_bag_carrier_has_room(
		&self,
		bag: ItemId,
		candidate: ItemId,
		weight: f32,
		character: &CharacterTraits,
	) -> bool {
		let Some(inventory) = self.item(bag).container() else {
			return true;
		};
		if !self.is_held(bag) || self.container(inventory).items().contains(&candidate) {
			return true;
		}
		room::fits(
			self.capacity_weight(inventory),
			weight,
			self.container_effective_capacity(inventory, character),
		)
	}
}
