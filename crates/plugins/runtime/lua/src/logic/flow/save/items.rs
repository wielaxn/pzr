//! Items and what they hold, as item records of the save format and back (spec/save/item-records.md I1 to I13). What the record keeps of an item: its type, its
//! condition, the age and cooked state of food, the uses of a drainable, the key of a key, the pages read of a book, the favourite mark, and the contents of a bag.
//! Whatever else the item has (fluids, a clothing look, a weapon's wear) is made again from its script when the record is read.

use pz_items::environment::ItemEnvironment;
use pz_items::inventory::{ContainerId, Item as LiveItem, ItemId, ItemStore, UNSET_KEY_ID};
use pz_save::SaveString;
use pz_save::item::{
	AlarmClock, BagContents, Clothing, Container, Food, Item, ItemGroup, ItemKind, ItemKindData,
	ItemOptions, ItemOrRaw, KeyData, Literature, Moveable, Weapon,
};

use super::registry::ItemRegistry;

/// The save type every item record of this build has.
const SAVE_TYPE: i8 = -1;
/// The name of the container record of a bag's contents (the stock writes the type of the bag's script).
const NO_CONTAINER_TYPE: &str = "none";
/// The capacity of a saved container: the bag's script gives it again when the item is made, so the record does not carry one.
const UNKNOWN_CAPACITY: i32 = 0;
/// Keys stand for one copy unless the stock's record says more.
const ONE_KEY: i8 = 1;

/// The records of the items a container holds, each in a group of its own.
pub fn container_record(
	store: &ItemStore,
	container: ContainerId,
	registry: &ItemRegistry,
) -> Container {
	let held = store.container(container);
	let groups = held
		.items()
		.iter()
		.filter_map(|&item| item_record(store, item, registry))
		.map(|record| ItemGroup {
			first: ItemOrRaw::Item(Box::new(record)),
			other_ids: Vec::new(),
		})
		.collect();
	Container {
		container_type: SaveString::from(NO_CONTAINER_TYPE),
		explored: false,
		groups,
		looted: false,
		capacity: UNKNOWN_CAPACITY,
	}
}

// pzr:dev D671 the record keeps the item's type, condition, uses, food age, key and pages read, and a bag's contents; the rest is made again from the script
/// The record of one item; none for an item whose type the registry does not know.
pub fn item_record(
	store: &ItemStore,
	item: ItemId,
	registry: &ItemRegistry,
) -> Option<Item> {
	let live = store.item(item);
	let number = registry.number_of(live.full_type())?;
	let kind = registry.kind_of_number(number);
	let use_count = live.drainable().map(|drainable| drainable.current_uses());
	Some(Item {
		registry_id: number,
		save_type: SAVE_TYPE,
		id: live.game_id(),
		use_count,
		condition: changed_condition(live),
		visual: None,
		colour: None,
		item_capacity: None,
		options: item_options(live),
		kind_data: kind_data(store, live, kind, registry),
	})
}

/// The condition when it is not the script's maximum.
fn changed_condition(live: &LiveItem) -> Option<i8> {
	let condition = live.condition();
	(condition.current() != condition.max()).then(|| condition.current().clamp(0, i32::from(i8::MAX)) as i8)
}

fn item_options(live: &LiveItem) -> ItemOptions {
	let fields = live.fields();
	let key_id = (fields.key_id() != UNSET_KEY_ID).then(|| fields.key_id());
	ItemOptions {
		favourite: fields.is_favorite(),
		key_id,
		..ItemOptions::default()
	}
}

fn kind_data(
	store: &ItemStore,
	live: &LiveItem,
	kind: ItemKind,
	registry: &ItemRegistry,
) -> ItemKindData {
	match kind {
		ItemKind::Plain => ItemKindData::Plain,
		ItemKind::Food => ItemKindData::Food(food_record(live)),
		ItemKind::Clothing => ItemKindData::Clothing(Clothing::default()),
		ItemKind::AlarmClockClothing => {
			ItemKindData::AlarmClockClothing(Clothing::default(), unset_alarm())
		}
		ItemKind::Weapon => ItemKindData::Weapon(Weapon::default()),
		ItemKind::Container => ItemKindData::Container(bag_record(store, live, registry)),
		ItemKind::Literature => ItemKindData::Literature(Literature {
			already_read_pages: Some(live.fields().already_read_pages()).filter(|pages| *pages > 0),
			..Literature::default()
		}),
		ItemKind::Key => ItemKindData::Key(KeyData {
			key_id: live.fields().key_id(),
			number_of_keys: ONE_KEY,
		}),
		ItemKind::Moveable => ItemKindData::Moveable(empty_moveable()),
		ItemKind::Radio => ItemKindData::Radio(empty_moveable(), None),
		ItemKind::AlarmClock => ItemKindData::AlarmClock(unset_alarm()),
		ItemKind::Opaque => ItemKindData::Opaque(Vec::new()),
	}
}

fn food_record(live: &LiveItem) -> Food {
	let Some(food) = live.food() else {
		return Food::default();
	};
	Food {
		age: food.age(),
		last_aged: food.age(),
		cooked: food.is_cooked(),
		burnt: food.is_burnt(),
		..Food::default()
	}
}

fn bag_record(
	store: &ItemStore,
	live: &LiveItem,
	registry: &ItemRegistry,
) -> BagContents {
	match live.inner_container() {
		Some(inner) => BagContents {
			container_id: 0,
			weight_reduction: store.container(inner).weight_reduction(),
			contents: container_record(store, inner, registry),
		},
		None => BagContents {
			container_id: 0,
			weight_reduction: 0,
			contents: empty_container(),
		},
	}
}

fn empty_container() -> Container {
	Container {
		container_type: SaveString::from(NO_CONTAINER_TYPE),
		explored: false,
		groups: Vec::new(),
		looted: false,
		capacity: UNKNOWN_CAPACITY,
	}
}

fn empty_moveable() -> Moveable {
	Moveable {
		world_sprite: SaveString::default(),
		light: None,
	}
}

fn unset_alarm() -> AlarmClock {
	AlarmClock {
		alarm_hour: 0,
		alarm_minutes: 0,
		alarm_set: false,
		ring_since: 0.0,
		force_do_not_ring: 0,
	}
}

/// Makes the item a record describes, outside every container, and gives it the state the record keeps. A bag gets its contents again.
pub fn restore_item(
	record: &Item,
	scripts: &ItemEnvironment,
	store: &mut ItemStore,
	registry: &ItemRegistry,
) -> Result<ItemId, String> {
	let full_type = registry
		.full_type_of(record.registry_id)
		.ok_or_else(|| format!("no item type has the number {}", record.registry_id))?;
	let item = scripts
		.make_item(store, full_type)
		.map_err(|why| format!("the item {full_type} is not made: {why}"))?;
	give_state(record, store, item);
	if let ItemKindData::Container(bag) = &record.kind_data {
		restore_contents(&bag.contents, scripts, store, registry, item);
	}
	Ok(item)
}

fn give_state(
	record: &Item,
	store: &mut ItemStore,
	item: ItemId,
) {
	let live = store.item_mut(item);
	if let Some(condition) = record.condition {
		live.condition_mut().set_current(i32::from(condition));
	}
	if let (Some(uses), Some(drainable)) = (record.use_count, live.drainable_mut()) {
		drainable.set_current_uses(uses);
	}
	if let (ItemKindData::Food(saved), Some(food)) = (&record.kind_data, live.food_mut()) {
		food.set_age(saved.age);
		food.set_cooked(saved.cooked);
		food.set_burnt(saved.burnt);
	}
	live.fields_mut().set_favorite(record.options.favourite);
	if let Some(key_id) = record.options.key_id {
		live.fields_mut().set_key_id(key_id);
	}
	if let (ItemKindData::Key(key), true) = (&record.kind_data, record.options.key_id.is_none()) {
		live.fields_mut().set_key_id(key.key_id);
	}
	if let ItemKindData::Literature(book) = &record.kind_data {
		live.fields_mut().set_already_read_pages(book.already_read_pages.unwrap_or(0));
	}
}

/// Puts the items of a container record into the container of the bag `bag`, in the record's order.
pub fn restore_contents(
	contents: &Container,
	scripts: &ItemEnvironment,
	store: &mut ItemStore,
	registry: &ItemRegistry,
	bag: ItemId,
) {
	let Some(inner) = store.item(bag).inner_container() else {
		return;
	};
	restore_into(contents, scripts, store, registry, inner);
}

/// Puts the items of a container record into `container`; an item that cannot be made is left out.
pub fn restore_into(
	contents: &Container,
	scripts: &ItemEnvironment,
	store: &mut ItemStore,
	registry: &ItemRegistry,
	container: ContainerId,
) {
	for group in &contents.groups {
		let ItemOrRaw::Item(record) = &group.first else {
			continue;
		};
		if let Ok(item) = restore_item(record, scripts, store, registry) {
			store.add_item(container, item);
		}
	}
}
