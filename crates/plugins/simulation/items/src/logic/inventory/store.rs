//! The store itself: making items and containers, putting items in and taking them out, hands and worn bag.

use pz_core::WorldRng;
use pz_data_items::items::{ItemCatalog, ItemScript};

use super::character::NEW_CHARACTER_MAX_WEIGHT;
use super::container::{Carrying, Container, Holder};
use super::floor::Floors;
use super::ids::{ContainerId, ItemId};
use super::item::Item;
use super::item_class::ItemClass;
use super::visual::ItemVisual;
use crate::logic::capacity::{CHARACTER_INVENTORY_CAPACITY, clamp_weight_reduction};
use crate::logic::clothing_looks::ClothingLook;
use crate::logic::drainable::UseOutcome;
use crate::logic::fluids::FluidContainer;
use crate::logic::food::{AgingSettings, WildFoodPoison, WorldAgeHours};
use crate::logic::loot_fill::LootBook;
use crate::logic::quirks::Quirks;
use crate::logic::tunables::Tunables;

/// CO11: a free container's capacity before anything sets it.
const NEW_FREE_CONTAINER_CAPACITY: i32 = 50;
/// CR3: the lowest id a new item is given.
pub const ITEM_ID_MIN: i32 = 1_233_423;
/// CR3: the highest id a new item is given.
pub const ITEM_ID_MAX: i32 = 2_147_483_646;
/// The script key that makes a key a padlock, which gets a random key id (CR7).
const PADLOCK_KEY: &str = "padlock";
/// CR7: padlock key ids lie below this number.
const PADLOCK_KEY_ID_BOUND: i32 = 10_000_000;
/// The index of the stream of creation draws (item ids, initial fluids) among the streams derived from a world seed.
const CREATION_DRAWS_STREAM: u64 = 1;
/// The index of the stream of floor draws among the streams derived from a world seed.
const FLOOR_DRAWS_STREAM: u64 = 2;
/// The index of the stream that picks the poisonous wild food of a world among the streams derived from a world seed.
const WILD_FOOD_STREAM: u64 = 3;

/// Items and containers, and the links between them.
#[derive(Debug, Clone)]
pub struct ItemStore {
	items: Vec<Item>,
	containers: Vec<Container>,
	quirks: Quirks,
	tunables: Tunables,
	/// The draws made when an item is created (its id, the fluid it starts with), a stream derived from the world seed ([`ItemStore::seed_creation_draws`]).
	creation_draws: WorldRng,
	/// The draws made when an item is put on a floor (where inside its square it lies), a stream of its own so that dropping never moves the creation draws.
	pub(super) floor_draws: WorldRng,
	/// Which wild berry and mushroom are poisonous in this world (eating.md E7).
	wild_food: WildFoodPoison,
	/// The inventories of the characters, in the order they were made: the places where an item can be held or worn.
	character_inventories: Vec<ContainerId>,
	/// The items on the floor of squares.
	pub(super) floors: Floors,
	/// The draws and the room counters of the loot fills, a stream of its own so that filling never moves the creation draws.
	loot: LootBook,
}

impl Default for ItemStore {
	fn default() -> ItemStore {
		ItemStore::with_tunables(Quirks::default(), Tunables::default())
	}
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
			creation_draws: WorldRng::for_stream(0, CREATION_DRAWS_STREAM),
			floor_draws: WorldRng::for_stream(0, FLOOR_DRAWS_STREAM),
			wild_food: WildFoodPoison::draw(&mut WorldRng::for_stream(0, WILD_FOOD_STREAM)),
			character_inventories: Vec::new(),
			floors: Floors::default(),
			loot: LootBook::default(),
		}
	}

	/// Derives the stream of creation draws from the world's seed, so a world made from the same seed makes the same items.
	pub fn seed_creation_draws(
		&mut self,
		world_seed: u64,
	) {
		self.creation_draws = WorldRng::for_stream(world_seed, CREATION_DRAWS_STREAM);
		self.floor_draws = WorldRng::for_stream(world_seed, FLOOR_DRAWS_STREAM);
		self.wild_food =
			WildFoodPoison::draw(&mut WorldRng::for_stream(world_seed, WILD_FOOD_STREAM));
		self.loot = LootBook::seeded(world_seed);
	}

	/// The loot fills' draws and room counters.
	pub fn loot_book_mut(&mut self) -> &mut LootBook {
		&mut self.loot
	}

	/// The gameplay numbers in force (vanilla unless the store was made with [`ItemStore::with_tunables`]).
	pub fn tunables(&self) -> &Tunables {
		&self.tunables
	}

	/// The quirk settings in force.
	pub fn quirks(&self) -> &Quirks {
		&self.quirks
	}

	/// `ItemContainer.new()` (CO11): a container on its own, of type `none`, with capacity 50 until set.
	pub fn add_free_container(&mut self) -> ContainerId {
		self.push_container(Container::new(Holder::Free, NEW_FREE_CONTAINER_CAPACITY))
	}

	/// `ItemContainer.new(name, square, parent)` (CO11): a free container whose type is the name.
	pub fn add_named_container(
		&mut self,
		name: &str,
	) -> ContainerId {
		let container = self.add_free_container();
		self.set_container_type(container, name);
		container
	}

	/// A character's own inventory: capacity 50, nothing held or worn, the new-character maximum weight.
	pub fn add_character_inventory(&mut self) -> ContainerId {
		let carrying = Carrying {
			primary_hand: None,
			secondary_hand: None,
			worn: Vec::new(),
			attached: None,
			max_weight: NEW_CHARACTER_MAX_WEIGHT,
		};
		let inventory = self.push_container(Container::new(
			Holder::Character(carrying),
			CHARACTER_INVENTORY_CAPACITY,
		));
		self.character_inventories.push(inventory);
		inventory
	}

	/// The inventories of the characters made so far.
	pub fn character_inventories(&self) -> &[ContainerId] {
		&self.character_inventories
	}

	/// `instanceItem`: a new item from its script, outside every container. A bag gets its inner container with the
	/// script's capacity and weight reduction.
	pub fn create_item(
		&mut self,
		script: &ItemScript,
		catalog: &ItemCatalog,
	) -> ItemId {
		let game_id = self.draw_item_id();
		let (mut item, bag) = Item::from_script(script, catalog, self.quirks, game_id);
		if let Some(food) = item.food_mut() {
			food.set_poison_power(self.wild_food.power_of(script.name(), food.poison_power()));
		}
		if item.class() == ItemClass::Key && script.key_is_true(PADLOCK_KEY) {
			item.fields_mut().set_key_id(self.draw_padlock_key_id());
		}
		let id = ItemId(self.items.len() as u32);
		self.items.push(item);
		if let Some(bag) = bag {
			let mut inner = Container::new(Holder::Item(id), bag.capacity);
			inner.weight_reduction = clamp_weight_reduction(bag.weight_reduction);
			inner.container_type = self.items[id.index()].type_name().to_owned();
			let inner_id = self.push_container(inner);
			self.items[id.index()].inner = Some(inner_id);
		}
		id
	}

	/// Gives `fill` the item's own fluid container and the stream of creation draws (the item's initial fluid is drawn from it); nothing happens
	/// for an item with no fluid container.
	pub fn fill_fluid_container(
		&mut self,
		item: ItemId,
		fill: impl FnOnce(&mut FluidContainer, &mut WorldRng),
	) {
		if let Some(container) = self.items[item.index()].fluid.as_mut() {
			fill(container, &mut self.creation_draws);
		}
	}

	/// OC19: gives a new item a model index drawn uniformly over `model_count` models (one of the item's by-index models).
	pub fn draw_model_index(
		&mut self,
		item: ItemId,
		model_count: usize,
	) {
		let index = self.creation_draws.below(model_count as u64) as i32;
		self.items[item.index()].creation_mut().set_model_index(index);
	}

	/// CR7: gives a new piece of clothing its look: a texture position from each list and a tint, drawn.
	pub fn give_visual(
		&mut self,
		item: ItemId,
		look: &ClothingLook,
	) {
		let visual = ItemVisual::draw(look, &mut self.creation_draws);
		self.items[item.index()].visual = Some(visual);
	}

	/// CR3: a random whole number from [`ITEM_ID_MIN`] to [`ITEM_ID_MAX`]; two items may share one by chance.
	fn draw_item_id(&mut self) -> i32 {
		let drawn =
			self.creation_draws.int_in_range(i64::from(ITEM_ID_MIN), i64::from(ITEM_ID_MAX));
		drawn.map_or(ITEM_ID_MIN, |id| id as i32)
	}

	/// CR7: the key id of a new padlock, a whole number from 0 up to [`PADLOCK_KEY_ID_BOUND`]. fitted: 400 stock draws lay between 15,176 and 9,996,754.
	fn draw_padlock_key_id(&mut self) -> i32 {
		self.creation_draws.below(PADLOCK_KEY_ID_BOUND as u64) as i32
	}

	pub(super) fn push_container(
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

	/// How many containers the store has made.
	pub(super) fn container_count(&self) -> usize {
		self.containers.len()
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
	/// [`ItemStore::check_add`] says whether the call is allowed at all (CO1).
	pub fn add_item(
		&mut self,
		container: ContainerId,
		item: ItemId,
	) {
		self.remove_item(item);
		let target = self.container_mut(container);
		target.items.push(item);
		target.mark_changed();
		self.items[item.index()].container = Some(container);
	}

	/// Takes the item out of the container it is in, if any (the container's list and the item's link).
	pub fn remove_item(
		&mut self,
		item: ItemId,
	) {
		let Some(container) = self.items[item.index()].container.take() else {
			return;
		};
		let source = self.container_mut(container);
		source.items.retain(|&held| held != item);
		source.mark_changed();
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

	pub(super) fn carrying_mut(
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
