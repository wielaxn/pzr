//! Lists of items handed back to Lua (`AddItems`, `RemoveAll`, the finders that give lists): a plain `ArrayList` of the item objects.

use pz_items::inventory::ItemId;
use pz_lua::{Exception, Return, Value};

use crate::support::builder::Ctx;
use crate::support::host::fail;
use crate::support::target::Target;

/// The class name of the lists the host makes.
const LIST_CLASS: &str = "ArrayList";

/// The Lua object that stands for an item.
pub fn item_value(
	c: &Ctx<'_, '_>,
	item: ItemId,
) -> Result<Value, Exception> {
	let object = {
		let world = c.host.world()?;
		c.host.object(&world, Target::Item(item))
	};
	let Return::Object {
		bits,
		class,
	} = object
	else {
		return Err(fail("an item is not an object"));
	};
	c.lua().make_object(bits, &class).map_err(|e| fail(e.to_string()))
}

/// A new `ArrayList` holding these items, in this order.
pub fn item_list(
	c: &Ctx<'_, '_>,
	items: &[ItemId],
) -> Result<Return, Exception> {
	let values = items.iter().map(|&item| item_value(c, item)).collect::<Result<Vec<_>, _>>()?;
	Ok(c.host.client().lists.make(LIST_CLASS, values))
}

/// An item, or nil.
pub fn item_or_nil(
	c: &Ctx<'_, '_>,
	item: Option<ItemId>,
) -> Result<Return, Exception> {
	match item {
		Some(item) => {
			let world = c.host.world()?;
			Ok(c.host.object(&world, Target::Item(item)))
		}
		None => Ok(Return::Null),
	}
}
