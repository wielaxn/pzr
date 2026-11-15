//! What lies on the floor of a square, as Lua sees it: the list `getWorldObjects` gives and the world object of an item
//! (spec: sim/inventory-engine.md CE3, CE5; the floor's rules are TR5).

use pz_items::inventory::{FloorSquare, ItemId};
use pz_lua::{Exception, Return};

use crate::support::builder::Ctx;
use crate::support::character_events::object_value;
use crate::support::host::fail;
use crate::support::target::{Square, Target};

/// The class name of the lists the host makes.
const LIST_CLASS: &str = "ArrayList";

/// The square a Lua square object names, as the store keys its floors.
pub fn floor_square(square: Square) -> FloorSquare {
	FloorSquare {
		x: square.x,
		y: square.y,
		z: square.z,
	}
}

/// `getWorldObjects`: a list of the world objects of the items on the square's floor, in the order they were put there.
pub fn world_objects(
	c: &Ctx<'_, '_>,
	square: Square,
) -> Result<Return, Exception> {
	let values = world_object_targets(c, square)?
		.into_iter()
		.map(|target| object_value(c, target))
		.collect::<Result<Vec<_>, _>>()
		.map_err(|e| fail(e.0))?;
	Ok(c.host.client().lists.make(LIST_CLASS, values))
}

/// The world objects of the items on the square's floor, in the order they were put there.
pub fn world_object_targets(
	c: &Ctx<'_, '_>,
	square: Square,
) -> Result<Vec<Target>, Exception> {
	let world = c.host.world()?;
	let items = world.items();
	Ok(items
		.floor_items(floor_square(square))
		.iter()
		.map(|lying| Target::WorldItem(lying.item))
		.collect())
}

/// `getWorldItem`: the world object of the item when it lies on a floor, else nil.
pub fn world_item(
	c: &Ctx<'_, '_>,
	item: ItemId,
) -> Result<Return, Exception> {
	let world = c.host.world()?;
	if world.items().floor_square_of(item).is_none() {
		return Ok(Return::Null);
	}
	Ok(c.host.object(&world, Target::WorldItem(item)))
}
