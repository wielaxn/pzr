//! The constants of the class table `ItemBodyLocation` (`ItemBodyLocation.HAT`), found by the text they print as (`base:hat`). A location an item or
//! the worn list hands back is the very constant the Lua compares it with, so `==` holds (spec: sim/inventory-engine.md CE2).

use std::cell::RefCell;
use std::collections::HashMap;

use pz_lua::{Exception, Lua, Return, Value};

use crate::support::builder::Ctx;
use crate::support::host::fail;

/// The global class table that holds the constants.
const CLASS_TABLE: &str = "ItemBodyLocation";

/// The constants of the table by the text each prints as, read once from the first call that finds the table.
#[derive(Default)]
pub struct LocationConstants {
	by_name: RefCell<Option<HashMap<String, Value>>>,
}

impl LocationConstants {
	/// The constant that prints as `name`, when the class table has one.
	pub fn constant(
		&self,
		lua: &Lua,
		name: &str,
	) -> Option<Value> {
		if self.by_name.borrow().is_none() {
			*self.by_name.borrow_mut() = read_table(lua);
		}
		self.by_name.borrow().as_ref()?.get(name).cloned()
	}
}

fn read_table(lua: &Lua) -> Option<HashMap<String, Value>> {
	let Ok(Value::Table(table)) = lua.globals().get_str(CLASS_TABLE) else {
		return None;
	};
	let Ok(Value::Function(pairs)) = lua.globals().get_str("pairs") else {
		return None;
	};
	let Ok(Value::Function(printer)) = lua.globals().get_str("tostring") else {
		return None;
	};
	let walk = pairs.call(&[Value::Table(table)]).ok()?;
	let (Some(Value::Function(step)), Some(state)) = (walk.first().cloned(), walk.get(1).cloned())
	else {
		return None;
	};
	let mut found = HashMap::new();
	let mut key = Value::Nil;
	loop {
		let next = step.call(&[state.clone(), key]).ok()?;
		let (Some(next_key), Some(value)) = (next.first().cloned(), next.get(1).cloned()) else {
			return Some(found);
		};
		if next_key.is_nil() {
			return Some(found);
		}
		if matches!(value, Value::Object(_))
			&& let Ok(printed) = printer.call(std::slice::from_ref(&value))
			&& let Some(text) = printed.first().and_then(Value::as_text)
		{
			found.insert(text, value);
		}
		key = next_key;
	}
}

/// The Lua object for the body location `name`: the constant of the class table when it has one, else an object of the world's own.
pub fn location_object(
	c: &Ctx<'_, '_>,
	name: &str,
) -> Result<Return, Exception> {
	if let Some(constant) = c.host.location_constants().constant(c.lua(), name) {
		return Ok(Return::Value(constant));
	}
	let world = c.host.world().map_err(|e| fail(e.0))?;
	Ok(c.host.object(&world, c.host.location(name)))
}
