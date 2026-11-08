//! The store itself: making items and containers, putting items in and taking them out, hands and worn bag.

use pz_data_items::items::{ItemCatalog, ItemScript};

use super::character::NEW_CHARACTER_MAX_WEIGHT;
use super::container::{BACK_LOCATION, Carrying, Container, Holder, WornItem};
use super::ids::{ContainerId, ItemId};
use super::item::Item;
use crate::logic::capacity::{CHARACTER_INVENTORY_CAPACITY, clamp_weight_reduction};
use crate::logic::drainable::UseOutcome;
use crate::logic::food::{AgingSettings, WorldAgeHours};
use crate::logic::quirks::Quirks;
use crate::logic::tunables::Tunables;

/// A free container's capacity before anything sets it.
const NEW_FREE_CONTAINER_CAPACITY: i32 = 0;

/// Items and containers, and the links between them.
#[derive(Debug, Clone, Default)]
pub struct ItemStore {
	items: Vec<Item>,
	containers: Vec<Container>,
	quirks: Quirks,
	tunables: Tunables,
}

impl ItemStore {
	/// An empty store with the given quirk settings.
	pub fn new(quirks: Quirks) -> ItemStore {
		ItemStore::with_tunables(quirks, Tunables::default())
	}

	/// An empty store with the given quirk settings and the gameplay numbers copied from the Lua table at start-up.
	pub fn with_tunables(
		quirks: Quirks,
		tunables: Tunables,
	) -> ItemStore {
		ItemStore {
			items: Vec::new(),
			containers: Vec::new(),
			quirks,
			tunables,
		}
	}

	/// The gameplay numbers in force (vanilla unless the store was made with [`ItemStore::with_tunables`]).
	pub fn tunables(&self) -> &Tunables {
		&self.tunables
	}

	/// The quirk settings in force.
	pub fn quirks(&self) -> &Quirks {
		&self.quirks
	}

	/// `ItemContainer.new`: a container on its own, with capacity 0 until set.
	pub fn add_free_container(&mut self) -> ContainerId {
		self.push_container(Container::new(Holder::Free, NEW_FREE_CONTAINER_CAPACITY))
	}

	/// A character's own inventory: capacity 50, nothing held or worn, the new-character maximum weight.
	pub fn add_character_inventory(&mut self) -> ContainerId {
		let carrying = Carrying {
			primary_hand: None,
			secondary_hand: None,
			worn: Vec::new(),
			max_weight: NEW_CHARACTER_MAX_WEIGHT,
		};
		self.push_container(Container::new(
			Holder::Character(carrying),
			CHARACTER_INVENTORY_CAPACITY,
		))
	}

	/// `instanceItem`: a new item from its script, made at world age `now`, outside every container. A bag gets its
	/// inner container with the script's capacity and weight reduction.
	pub fn create_item(
		&mut self,
		script: &ItemScript,
		catalog: &ItemCatalog,
		now: WorldAgeHours,
	) -> ItemId {
		let (item, bag) = Item::from_script(script, catalog, now, self.quirks);
		let id = ItemId(self.items.len() as u32);
		self.items.push(item);
		if let Some(bag) = bag {
			let mut inner = Container::new(Holder::Item(id), bag.capacity);
			inner.weight_reduction = clamp_weight_reduction(bag.weight_reduction);
			let inner_id = self.push_container(inner);
			self.items[id.index()].inner = Some(inner_id);
		}
		id
	}

	fn push_container(
		&mut self,
		container: Container,
	) -> ContainerId {
		self.containers.push(container);
		ContainerId((self.containers.len() - 1) as u32)
	}

	/// The item. Panics for an id from another store.
	pub fn item(
		&self,
		id: ItemId,
	) -> &Item {
		&self.items[id.index()]
	}

	/// The item, to change it.
	pub fn item_mut(
		&mut self,
		id: ItemId,
	) -> &mut Item {
		&mut self.items[id.index()]
	}

	/// The container. Panics for an id from another store.
	pub fn container(
		&self,
		id: ContainerId,
	) -> &Container {
		&self.containers[id.index()]
	}

	pub(super) fn container_mut(
		&mut self,
		id: ContainerId,
	) -> &mut Container {
		&mut self.containers[id.index()]
	}

	/// R6 `AddItem`: puts the item into the container whatever its capacity. An item in another container leaves it.
	pub fn add_item(
		&mut self,
		container: ContainerId,
		item: ItemId,
	) {
		self.remove_item(item);
		self.container_mut(container).items.push(item);
		self.items[item.index()].container = Some(container);
	}

	/// Takes the item out of the container it is in, if any.
	pub fn remove_item(
		&mut self,
		item: ItemId,
	) {
		let Some(container) = self.items[item.index()].container.take() else {
			return;
		};
		self.container_mut(container).items.retain(|&held| held != item);
	}

	/// `setCapacity` on a container.
	pub fn set_container_capacity(
		&mut self,
		container: ContainerId,
		capacity: i32,
	) {
		self.container_mut(container).set_capacity = capacity;
	}

	/// `setWeightReduction` on a container (C4).
	pub fn set_container_weight_reduction(
		&mut self,
		container: ContainerId,
		percent: i32,
	) {
		self.container_mut(container).weight_reduction = clamp_weight_reduction(percent);
	}

	/// `setType` on a container (`fridge`, `freezer`, ...).
	pub fn set_container_type(
		&mut self,
		container: ContainerId,
		container_type: &str,
	) {
		self.container_mut(container).container_type = container_type.to_owned();
	}

	/// W7: sets the most weight the character carries before being over-encumbered (the body update does this).
	pub fn set_character_max_weight(
		&mut self,
		inventory: ContainerId,
		max_weight: f32,
	) {
		if let Some(carrying) = self.carrying_mut(inventory) {
			carrying.max_weight = max_weight;
		}
	}

	/// The item in the character's primary hand.
	pub fn primary_hand(
		&self,
		inventory: ContainerId,
	) -> Option<ItemId> {
		match self.container(inventory).holder() {
			Holder::Character(carrying) => carrying.primary_hand,
			_ => None,
		}
	}

	/// The item in the character's secondary hand.
	pub fn secondary_hand(
		&self,
		inventory: ContainerId,
	) -> Option<ItemId> {
		match self.container(inventory).holder() {
			Holder::Character(carrying) => carrying.secondary_hand,
			_ => None,
		}
	}

	/// `setPrimaryHandItem` for the character whose inventory this is.
	pub fn set_primary_hand(
		&mut self,
		inventory: ContainerId,
		item: Option<ItemId>,
	) {
		if let Some(carrying) = self.carrying_mut(inventory) {
			carrying.primary_hand = item;
		}
	}

	/// `setSecondaryHandItem`.
	pub fn set_secondary_hand(
		&mut self,
		inventory: ContainerId,
		item: Option<ItemId>,
	) {
		if let Some(carrying) = self.carrying_mut(inventory) {
			carrying.secondary_hand = item;
		}
	}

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

	/// `setWornItem`: the item is worn at the body location, replacing what was worn there. The item stays where it
	/// is in the store (it is not moved into the inventory, so it adds no carried weight).
	pub fn wear_at(
		&mut self,
		inventory: ContainerId,
		location: &str,
		item: ItemId,
	) {
		let Some(carrying) = self.carrying_mut(inventory) else {
			return;
		};
		carrying.worn.retain(|worn| worn.location != location);
		carrying.worn.push(WornItem {
			location: location.to_owned(),
			item,
		});
	}

	/// The item worn at a body location, if any.
	pub fn worn_at(
		&self,
		inventory: ContainerId,
		location: &str,
	) -> Option<ItemId> {
		match self.container(inventory).holder() {
			Holder::Character(carrying) => {
				carrying.worn.iter().find(|worn| worn.location == location).map(|worn| worn.item)
			}
			_ => None,
		}
	}

	/// Every worn item, in the order they were put on.
	pub fn worn_items(
		&self,
		inventory: ContainerId,
	) -> Vec<ItemId> {
		match self.container(inventory).holder() {
			Holder::Character(carrying) => carrying.worn.iter().map(|worn| worn.item).collect(),
			_ => Vec::new(),
		}
	}

	fn carrying_mut(
		&mut self,
		inventory: ContainerId,
	) -> Option<&mut Carrying> {
		match &mut self.container_mut(inventory).holder {
			Holder::Character(carrying) => Some(carrying),
			_ => None,
		}
	}

	/// D4 `Use` on a drainable: takes a use away; an item used up that is not kept leaves its container.
	pub fn use_drainable(
		&mut self,
		item: ItemId,
	) {
		let quirks = self.quirks;
		let Some(drainable) = self.items[item.index()].drainable_mut() else {
			return;
		};
		if drainable.use_once(&quirks) == UseOutcome::LeavesContainer {
			self.remove_item(item);
		}
	}

	/// F3 and F4 `updateAge` on a food: ages it to world age `now`, slowed when it sits in a fridge or freezer
	/// (outermost container) with no power network.
	pub fn update_food_age(
		&mut self,
		item: ItemId,
		now: WorldAgeHours,
		settings: &AgingSettings,
	) {
		let in_unpowered_fridge = self.in_unpowered_fridge(item);
		if let Some(food) = self.items[item.index()].food_mut() {
			food.update_age(now, in_unpowered_fridge, settings);
		}
	}

	/// Whether the outermost container the item is in (through any bags) is a fridge or freezer. A free container has
	/// no power network behind it; powered fridges are not specified.
	fn in_unpowered_fridge(
		&self,
		item: ItemId,
	) -> bool {
		let Some(mut container) = self.items[item.index()].container else {
			return false;
		};
		while let Holder::Item(bag) = self.container(container).holder {
			match self.items[bag.index()].container {
				Some(outer) => container = outer,
				None => break,
			}
		}
		let outermost = self.container(container);
		outermost.is_fridge() || outermost.is_freezer()
	}
}
