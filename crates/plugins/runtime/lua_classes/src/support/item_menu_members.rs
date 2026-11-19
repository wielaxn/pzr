//! What the inventory's context menu asks of an item that no rule of ours answered: the model the item stands as on the ground, the tracks of an animal, the
//! recorded media, the components, two-handed use, and whether the item is a source of water (probe `CL_cleanup`: the stock's answers for a food, a tool, a
//! bag, a drink, a book, a pistol and nails; the stock's instance dump of every item: only an item with a fluid container holding water answers yes).

use pz_lua::{Exception, ParamType, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::item_calls::{read_item, this_item};

/// The kinds of fluid that make a source of water: clean and tainted water.
const WATER_FLUIDS: [&str; 2] = ["Water", "TaintedWater"];

/// Adds the members to `InventoryItem`.
pub fn item_menu_members(b: ClassBuilder) -> ClassBuilder {
	b.method("getWorldStaticItem", &[], "String", world_static_item)
		// pzr:dev D747 an item is no animal's tracks and holds no recorded media: both answer nil
		.method("getAnimalTracks", &[], "AnimalTracks", |_| Ok(Return::Null))
		.method("getMediaData", &[], "MediaData", |_| Ok(Return::Null))
		// pzr:dev D747 an item holds no entity component: the question about one answers no
		.method("hasComponent", &[ParamType::Object], "boolean", |_| Ok(Return::Bool(false)))
		.method("isTwoHandWeapon", &[], "boolean", |_| Ok(Return::Bool(false)))
		.method("isWaterSource", &[], "boolean", is_water_source)
}

/// The model the item shows as on the ground: the script's world model with its module; nil when the script names none (a weapon is drawn from its own model).
fn world_static_item(c: &Ctx<'_, '_>) -> Result<Return, Exception> {
	let full_type = read_item(c, |item| item.full_type().to_owned())?;
	let world = c.host.world()?;
	let Ok(data) = world.item_data() else {
		return Ok(Return::Null);
	};
	let model = data.catalog.get(&full_type).and_then(|script| script.world_static_model());
	Ok(model.map_or(Return::Null, |name| Return::Text(name.to_owned())))
}

// pzr:dev D747 an item is a source of water when its own fluid container holds clean or tainted water, never by its script's water flag; a mix of water and another fluid is not measured
/// Whether the item gives water to drink or fill from.
fn is_water_source(c: &Ctx<'_, '_>) -> Result<Return, Exception> {
	let item = this_item(c)?;
	let mut world = c.host.world_mut()?;
	let data = world.item_data().map_err(|why| Exception(why.to_string()))?;
	let waters: Vec<_> = WATER_FLUIDS.iter().filter_map(|name| data.fluids.find(name)).collect();
	let mut items = world.items_mut();
	let holds_water = items
		.item_mut(item)
		.fluid_container_mut()
		.is_some_and(|container| waters.iter().any(|water| container.contains(*water)));
	Ok(Return::Bool(holds_water))
}
