//! Filling a container from the tables (loot-spawning.md LT1, LT3, LT8): the plan of the rules, the items made through the item creation path, the
//! explored flag and the `OnFillContainer` event.

use std::rc::Rc;
use std::sync::Arc;

use pz_items::environment::{EmptySuffix, ItemEnvironment};
use pz_items::inventory::{ContainerId, ItemId};
use pz_items::loot_fill::{
	BagRequest, CatalogItems, FillPlace, FillRequest, LootOptions, LootTables, PlannedItem,
	SpawnedItem, give_state_at_spawn, load_magazine, plan_bag_fill, plan_fill,
};
use pz_lua::{Exception, Value};

use super::place::{MapPlace, NoPlace};
use crate::support::builder::Ctx;
use crate::support::character_events::{fire_event, object_value};
use crate::support::host::fail;
use crate::support::item_creation::make_item_from_text;
use crate::support::target::Target;

/// The event the fill raises when it is done.
const FILL_EVENT: &str = "OnFillContainer";
/// What the event names for a container in no room.
const NO_ROOM_NAME: &str = "none";
const HOURS_PER_DAY: f32 = 24.0;

/// LT1, LT2: a map object seen for the first time has its first container filled when it is not explored; its other containers wait for the first
/// open (LT3).
// pzr:dev D491 a map object is filled when a script first lists it on its square, not when its chunk loads: the world holds no containers before that
pub fn fill_at_first_sight(
	c: &Ctx<'_, '_>,
	object: u32,
) -> Result<(), Exception> {
	let Some(first) = c.host.object_book().containers_of(object).first().copied() else {
		return Ok(());
	};
	if c.host.world()?.items().container(first).is_explored() {
		return Ok(());
	}
	// pzr:dev D494 a host with no item scripts fills nothing and leaves the container unexplored: there is no item to make
	if c.host.world()?.item_data().is_err() {
		return Ok(());
	}
	fill_container(c, first)
}

/// The rooms the shipped Lua lists as rooms whose bags stay empty (LT7).
const NO_CONTAINER_FILL_ROOMS: &str = "NoContainerFillRooms";

/// What one fill shares between its container and the bags it spawns.
struct Filling<'x, 'y, 'z> {
	c: &'x Ctx<'y, 'z>,
	tables: Rc<LootTables>,
	options: Rc<LootOptions>,
	environment: Arc<ItemEnvironment>,
	world_age_hours: f32,
	/// LT7: the container stands in a room whose bags stay empty.
	bags_stay_empty: bool,
}

/// Fills the container by the rules and marks it explored (LT1, LT3): items are added to what it holds, the way a respawn adds them. A container that
/// stands on no square, such as the inside of a key ring or a bag, gets nothing and keeps its explored flag (L21, measured by `inv_inner_fill`).
pub fn fill_container(
	c: &Ctx<'_, '_>,
	container: ContainerId,
) -> Result<(), Exception> {
	if c.host.container_places().square(container).is_none() {
		return Ok(());
	}
	let environment = c.host.world()?.item_data().map_err(fail)?;
	let world_age_hours = c.host.world()?.item_age().0;
	let client = c.host.client();
	let place: Box<dyn FillPlace + '_> =
		match (c.host.terrain(), c.host.container_places().square(container)) {
			(Some(terrain), Some(square)) => Box::new(MapPlace::new(terrain, client, square)),
			_ => Box::new(NoPlace),
		};
	let room_name = place.room().map(|room| room.name.to_owned());
	let filling = Filling {
		c,
		tables: c.host.loot().tables(c.lua())?,
		options: c.host.loot().options(c.host),
		environment,
		world_age_hours,
		bags_stay_empty: room_name.as_deref().is_some_and(|room| room_keeps_bags_empty(c, room)),
	};
	let plan = filling.plan_container(container, place.as_ref())?;
	filling.make_items(container, &plan)?;
	c.host.world_mut()?.items_mut().set_explored(container, true);
	fire_filled(c, container, room_name.as_deref())
}

/// LT7: whether the shipped table of rooms that do not fill their bags names the room.
fn room_keeps_bags_empty(
	c: &Ctx<'_, '_>,
	room: &str,
) -> bool {
	let Ok(Value::Table(rooms)) = c.lua().globals().get_str(NO_CONTAINER_FILL_ROOMS) else {
		return false;
	};
	rooms.get_str(room).is_ok_and(|entry| !entry.is_nil())
}

impl Filling<'_, '_, '_> {
	/// The plan of the rules for the container, from what it is and holds now.
	// pzr:dev D496 a body's container is filled from the generic list of its sex only: the list of its outfit and the pocket loot made at death are not rolled
	fn plan_container(
		&self,
		container: ContainerId,
		place: &dyn FillPlace,
	) -> Result<Vec<PlannedItem>, Exception> {
		let mut world = self.c.host.world_mut()?;
		let mut store = world.items_mut();
		let container_type = store.container(container).container_type().to_owned();
		let request = FillRequest {
			container_type: &container_type,
			capacity: store.container_capacity(container),
			held_weight: store.container_contents_weight(container),
			world_age_hours: self.world_age_hours,
		};
		let items = CatalogItems {
			catalog: &self.environment.catalog,
		};
		Ok(plan_fill(request, &self.tables, &items, &self.options, place, store.loot_book_mut()))
	}

	/// Makes the planned items in order and puts them in the container.
	fn make_items(
		&self,
		container: ContainerId,
		plan: &[PlannedItem],
	) -> Result<(), Exception> {
		for planned in plan {
			self.make_planned_item(container, planned)?;
		}
		Ok(())
	}

	/// Makes one planned item, puts it in the container, gives it its state at spawn and, when it is a bag, its contents.
	// pzr:dev D497 a recorded-media item is not replaced by a random recording and keys are not limited by the building's allowance
	fn make_planned_item(
		&self,
		container: ContainerId,
		planned: &PlannedItem,
	) -> Result<(), Exception> {
		let Some(item) = make_item_from_text(self.c, &planned.create_text, EmptySuffix::Allowed)?
		else {
			return Ok(());
		};
		{
			let mut world = self.c.host.world_mut()?;
			let mut items = world.items_mut();
			items.add_item(container, item);
			self.give_state(&mut items, item, planned);
		}
		self.fill_bag(item)
	}

	/// LT10 to LT19: the item's condition, uses, age, cooking, wetness and rounds by the switches of the list it came from.
	fn give_state(
		&self,
		items: &mut pz_items::ItemStore,
		item: ItemId,
		planned: &PlannedItem,
	) {
		let full_type = items.item(item).full_type().to_owned();
		let Some(script) = self.environment.catalog.get(&full_type) else {
			return;
		};
		give_state_at_spawn(
			items,
			SpawnedItem {
				item,
				script,
				flags: planned.flags,
				world_age_days: self.world_age_hours / HOURS_PER_DAY,
			},
		);
		if let Some(rounds) = planned.loaded_rounds {
			load_magazine(items, item, rounds);
		}
	}

	/// LT7, L18: a bag a fill spawned is filled from the list of its own type, unless its room keeps bags empty.
	fn fill_bag(
		&self,
		bag: ItemId,
	) -> Result<(), Exception> {
		if self.bags_stay_empty {
			return Ok(());
		}
		let (inner, type_name) = {
			let world = self.c.host.world()?;
			let items = world.items();
			let item = items.item(bag);
			let Some(inner) = item.inner_container() else {
				return Ok(());
			};
			(inner, item.type_name().to_owned())
		};
		let Some(list) = self.tables.top_list(&type_name) else {
			return Ok(());
		};
		let plan = {
			let mut world = self.c.host.world_mut()?;
			let mut store = world.items_mut();
			let request = BagRequest {
				capacity: store.container_capacity(inner),
				world_age_hours: self.world_age_hours,
			};
			let items = CatalogItems {
				catalog: &self.environment.catalog,
			};
			plan_bag_fill(request, list, &items, &self.options, store.loot_book_mut())
		};
		self.make_items(inner, &plan)
	}
}

/// LT8: `OnFillContainer(room name, container type, container)`.
// pzr:dev D493 the event names the room `none` for a container in no room: the stock's argument there is not measured
fn fire_filled(
	c: &Ctx<'_, '_>,
	container: ContainerId,
	room_name: Option<&str>,
) -> Result<(), Exception> {
	let kind = c.host.world()?.items().container(container).container_type().to_owned();
	let object = object_value(c, Target::Container(container))?;
	fire_event(
		c,
		FILL_EVENT,
		vec![Value::text(room_name.unwrap_or(NO_ROOM_NAME)), Value::text(&kind), object],
	)
}
