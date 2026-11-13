//! Helpers shared by the class files that were one file in the first sim API (support/sim_item.rs).

use pz_items::inventory::{Item, ItemClass, ItemId};
use pz_lua::{Exception, Return};

use crate::support::builder::Ctx;
use crate::support::host::fail;
use crate::support::target::Target;

/// The class Lua sees for an item: the one its script's `ItemType` makes (spec: sim/inventory-engine.md SU4).
pub fn item_class(item: &Item) -> &'static str {
	match item.class() {
		ItemClass::Plain => "ComboItem",
		ItemClass::Food => "Food",
		ItemClass::Drainable => "DrainableComboItem",
		ItemClass::Weapon => "HandWeapon",
		ItemClass::Clothing => "Clothing",
		ItemClass::Container => "InventoryContainer",
		ItemClass::Literature => "Literature",
		ItemClass::Key => "Key",
		ItemClass::WeaponPart => "WeaponPart",
		ItemClass::Map => "MapItem",
		ItemClass::AlarmClock => "AlarmClock",
		ItemClass::AlarmClockClothing => "AlarmClockClothing",
		ItemClass::Radio => "Radio",
		ItemClass::Moveable => "Moveable",
		ItemClass::Animal => "AnimalInventoryItem",
	}
}

pub(crate) fn this_item(c: &Ctx<'_, '_>) -> Result<ItemId, Exception> {
	match c.this()? {
		Target::Item(item) => Ok(item),
		_ => Err(fail("not an item")),
	}
}

/// What `read` makes of the item the call was made on.
pub fn read_item<R>(
	c: &Ctx<'_, '_>,
	read: impl FnOnce(&Item) -> R,
) -> Result<R, Exception> {
	let item = this_item(c)?;
	let world = c.host.world()?;
	Ok(read(world.items().item(item)))
}

/// A text, or nil for none.
pub fn text_or_nil(text: Option<&str>) -> Return {
	text.map_or(Return::Null, |text| Return::Text(text.to_owned()))
}
