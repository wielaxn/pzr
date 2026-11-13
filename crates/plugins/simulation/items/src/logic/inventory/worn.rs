//! A character's worn list (CE2, CE3, clothing W1 to W4): what is worn where, kept in the layering order of the body location group, with the
//! removal of what a newly worn item pushes off. Spec: sim/inventory-engine.md CE2, sim/clothing.md W1 to W4.

use super::container::{BACK_LOCATION, Holder, WornItem};
use super::ids::{ContainerId, ItemId};
use super::store::ItemStore;
use super::wear_rules::{NoWearRules, WearRules};

impl ItemStore {
	/// `setClothingItem_Back`: the bag worn on the back replaces any worn item.
	pub fn wear_on_back(
		&mut self,
		inventory: ContainerId,
		item: Option<ItemId>,
	) {
		if let Some(carrying) = self.carrying_mut(inventory) {
			carrying.worn = item
				.into_iter()
				.map(|item| WornItem {
					location: BACK_LOCATION.to_owned(),
					item,
				})
				.collect();
		}
	}

	/// `setWornItem` without a location group: the item is worn at the location, replacing what was worn there. The item stays where it is in
	/// the store (it is not moved into the inventory, so it adds no carried weight).
	pub fn wear_at(
		&mut self,
		inventory: ContainerId,
		location: &str,
		item: ItemId,
	) {
		self.wear_item(inventory, location, item, &NoWearRules);
	}

	/// `setWornItem` (W2): wearing never fails; the item at the same location and every item whose location excludes this one leave the worn list.
	/// The list stays in the group's order. Returns the items that left, in list order; they stay wherever they were in the store.
	pub fn wear_item(
		&mut self,
		inventory: ContainerId,
		location: &str,
		item: ItemId,
		rules: &dyn WearRules,
	) -> Vec<ItemId> {
		let Some(carrying) = self.carrying_mut(inventory) else {
			return Vec::new();
		};
		let (kept, removed): (Vec<WornItem>, Vec<WornItem>) =
			std::mem::take(&mut carrying.worn).into_iter().partition(|worn| {
				worn.location != location && !rules.excludes(&worn.location, location)
			});
		carrying.worn = kept;
		let place = carrying
			.worn
			.iter()
			.position(|worn| rank(rules, &worn.location) > rank(rules, location))
			.unwrap_or(carrying.worn.len());
		carrying.worn.insert(
			place,
			WornItem {
				location: location.to_owned(),
				item,
			},
		);
		removed.into_iter().map(|worn| worn.item).collect()
	}

	/// `removeWornItem`: takes the item off the worn list; the item stays where it is. Returns whether it was worn.
	pub fn remove_worn(
		&mut self,
		inventory: ContainerId,
		item: ItemId,
	) -> bool {
		let Some(carrying) = self.carrying_mut(inventory) else {
			return false;
		};
		let before = carrying.worn.len();
		carrying.worn.retain(|worn| worn.item != item);
		carrying.worn.len() != before
	}

	/// `clearWornItems`: empties the list and returns what was worn, in list order.
	pub fn clear_worn(
		&mut self,
		inventory: ContainerId,
	) -> Vec<ItemId> {
		let Some(carrying) = self.carrying_mut(inventory) else {
			return Vec::new();
		};
		std::mem::take(&mut carrying.worn).into_iter().map(|worn| worn.item).collect()
	}

	/// The item worn at a body location, if any.
	pub fn worn_at(
		&self,
		inventory: ContainerId,
		location: &str,
	) -> Option<ItemId> {
		self.worn_entries(inventory)
			.iter()
			.find(|worn| worn.location == location)
			.map(|worn| worn.item)
	}

	/// Every worn item, in the list's order.
	pub fn worn_items(
		&self,
		inventory: ContainerId,
	) -> Vec<ItemId> {
		self.worn_entries(inventory).iter().map(|worn| worn.item).collect()
	}

	/// The worn list: each location with its item, in the list's order.
	pub fn worn_entries(
		&self,
		inventory: ContainerId,
	) -> &[WornItem] {
		match self.container(inventory).holder() {
			Holder::Character(carrying) => &carrying.worn,
			_ => &[],
		}
	}

	/// The location the item is worn at.
	pub fn worn_location_of(
		&self,
		inventory: ContainerId,
		item: ItemId,
	) -> Option<&str> {
		self.worn_entries(inventory)
			.iter()
			.find(|worn| worn.item == item)
			.map(|worn| worn.location.as_str())
	}

	/// Whether the character whose inventory this is wears the item.
	pub fn is_worn_by(
		&self,
		inventory: ContainerId,
		item: ItemId,
	) -> bool {
		self.worn_location_of(inventory, item).is_some()
	}

	/// Whether any character wears the item (`isWorn`): a worn item removed from the inventory is still worn (W4).
	pub fn is_worn_by_anyone(
		&self,
		item: ItemId,
	) -> bool {
		self.character_inventories().iter().any(|&inventory| self.is_worn_by(inventory, item))
	}
}

/// A location's place in the group's order; a location the group lacks sorts after all the others.
fn rank(
	rules: &dyn WearRules,
	location: &str,
) -> usize {
	rules.position(location).unwrap_or(usize::MAX)
}
