//! Making an item from a type text for a Lua call (`instanceItem`, `ItemContainer:AddItem(text)`) and running the creation function its script
//! names (spec: sim/inventory-engine.md CR1, CR2, CR6, CR8; sim/item-oncreate.md OC1). Every item made this way is flagged initialised once the
//! function, if any, has run (measured on all 5,092 scripts).
//!
//! The function runs after the item has its fields, fluid and look and before an `Empty` suffix takes the fluid out. A name that names no
//! function does nothing; an error in a function is logged and the item is still made.

use pz_items::environment::EmptySuffix;
use pz_items::inventory::ItemId;
use pz_lua::{Exception, Function, Value};

use crate::support::builder::Ctx;
use crate::support::host::fail;
use crate::support::target::Target;

/// The separator of the parts of a function's name in a script's `OnCreate` (`ItemCodeOnCreate.onCreateIDCard`).
const NAME_SEPARATOR: char = '.';

/// Makes the item `text` names, or nothing when it names none, and runs its creation function. The world is not borrowed while the function runs:
/// it calls back into the item's members.
pub fn make_item_from_text(
	c: &Ctx<'_, '_>,
	text: &str,
	empty_suffix: EmptySuffix,
) -> Result<Option<ItemId>, Exception> {
	let (started, hook) = {
		let mut world = c.host.world_mut()?;
		let Some(started) = world.start_item_from_text(text, empty_suffix).map_err(fail)? else {
			return Ok(None);
		};
		let hook = world.items().item(started.item).facts().on_create().map(str::to_owned);
		(started, hook)
	};
	if let Some(hook) = hook {
		run_creation_function(c, started.item, &hook)?;
	}
	let mut world = c.host.world_mut()?;
	world.items_mut().item_mut(started.item).fields_mut().mark_initialised();
	world.finish_new_item(started).map_err(fail)?;
	Ok(Some(started.item))
}

/// Calls the Lua function `hook` names with the new item. A name that names no function does nothing; an error in the function is logged and
/// does not undo the creation.
fn run_creation_function(
	c: &Ctx<'_, '_>,
	item: ItemId,
	hook: &str,
) -> Result<(), Exception> {
	let Some(function) = function_named(c, hook) else {
		return Ok(());
	};
	let object = {
		let world = c.host.world()?;
		c.host.object(&world, Target::Item(item))
	};
	let pz_lua::Return::Object {
		bits,
		class,
	} = object
	else {
		return Err(fail("an item is not an object"));
	};
	let value = c.lua().make_object(bits, &class).map_err(|e| fail(e.to_string()))?;
	if let Err(error) = function.call(&[value]) {
		note_hook_problem(c, format!("the creation function {hook} failed: {}", error.message()));
	}
	Ok(())
}

/// The Lua function a dotted global name (`Fishing.onCreateFish`) names.
fn function_named(
	c: &Ctx<'_, '_>,
	name: &str,
) -> Option<Function> {
	let mut parts = name.split(NAME_SEPARATOR);
	let mut value = c.lua().globals().get_str(parts.next()?).ok()?;
	for part in parts {
		let Value::Table(table) = value else {
			return None;
		};
		value = table.get_str(part).ok()?;
	}
	match value {
		Value::Function(function) => Some(function),
		_ => None,
	}
}

fn note_hook_problem(
	c: &Ctx<'_, '_>,
	message: String,
) {
	c.host.client().console.borrow_mut().push(message);
}
