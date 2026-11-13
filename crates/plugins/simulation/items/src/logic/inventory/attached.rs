//! The character's attached list (CE4): the items hung on the locations of a group (belt, holster, back) and kept in the inventory.
//! Spec: sim/inventory-engine.md CE4.

use super::container::Holder;
use super::ids::{ContainerId, ItemId};
use super::store::ItemStore;

/// One attached item and the location of the group it hangs on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttachedEntry {
	/// The location's name in the group (`Belt Left`).
	pub location: String,
	pub item: ItemId,
}

/// The list a character makes for a group of locations: empty until items are attached.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttachedList {
	/// The group the list was made for (`Human`).
	pub group: String,
	/// The attached items, in the order they were attached.
	pub entries: Vec<AttachedEntry>,
}

impl ItemStore {
	/// `initAttachedItems`: gives the character an empty list for a group of locations (CE4). A character has none until this is called.
	pub fn init_attached(
		&mut self,
		inventory: ContainerId,
		group: &str,
	) {
		if let Some(carrying) = self.carrying_mut(inventory) {
			carrying.attached = Some(AttachedList {
				group: group.to_owned(),
				entries: Vec::new(),
			});
		}
	}

	/// The group the character's list was made for, `None` while it has no list.
	pub fn attached_group(
		&self,
		inventory: ContainerId,
	) -> Option<&str> {
		self.attached_list(inventory).map(|list| list.group.as_str())
	}

	/// The attached items in the order they were attached; empty while the character has no list.
	pub fn attached_entries(
		&self,
		inventory: ContainerId,
	) -> &[AttachedEntry] {
		self.attached_list(inventory).map_or(&[], |list| list.entries.as_slice())
	}

	/// `getAttachedItem`: the item attached at the location.
	pub fn attached_at(
		&self,
		inventory: ContainerId,
		location: &str,
	) -> Option<ItemId> {
		self.attached_entries(inventory)
			.iter()
			.find(|entry| entry.location == location)
			.map(|entry| entry.item)
	}

	/// `setAttachedItem`: hangs the item on the location, replacing what hung there. The caller has checked that the group has the location
	/// (CE4: an unknown location stores nothing); a character without a list stores nothing. The item stays in the inventory.
	pub fn set_attached(
		&mut self,
		inventory: ContainerId,
		location: &str,
		item: ItemId,
	) {
		let Some(list) = self.attached_list_mut(inventory) else {
			return;
		};
		// pzr:dev D287 the list keeps the order of attaching and lets one item hang at two locations; the stock's order is not measured
		list.entries.retain(|entry| entry.location != location);
		list.entries.push(AttachedEntry {
			location: location.to_owned(),
			item,
		});
	}

	/// `removeAttachedItem`: takes the item off the list. The item's slot fields keep their values (CE4). Returns whether it was attached.
	pub fn remove_attached(
		&mut self,
		inventory: ContainerId,
		item: ItemId,
	) -> bool {
		let Some(list) = self.attached_list_mut(inventory) else {
			return false;
		};
		let before = list.entries.len();
		list.entries.retain(|entry| entry.item != item);
		list.entries.len() != before
	}

	/// The location the item hangs on.
	pub fn attached_location_of(
		&self,
		inventory: ContainerId,
		item: ItemId,
	) -> Option<&str> {
		self.attached_entries(inventory)
			.iter()
			.find(|entry| entry.item == item)
			.map(|entry| entry.location.as_str())
	}

	fn attached_list(
		&self,
		inventory: ContainerId,
	) -> Option<&AttachedList> {
		match self.container(inventory).holder() {
			Holder::Character(carrying) => carrying.attached.as_ref(),
			_ => None,
		}
	}

	fn attached_list_mut(
		&mut self,
		inventory: ContainerId,
	) -> Option<&mut AttachedList> {
		self.carrying_mut(inventory)?.attached.as_mut()
	}
}
