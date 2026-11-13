//! The mod data table of an item: a plain Lua table the item keeps for scripts (`getModData`), started from the defaults the item's script gives
//! (spec: sim/inventory-engine.md CR4). The table is made the first time anyone asks for it; the same table comes back every time.

use std::cell::RefCell;
use std::collections::HashMap;

use pz_items::inventory::ItemId;
use pz_lua::{Exception, Lua, Table, Value};

use crate::support::host::fail;

/// The mod data tables of the items of one host.
#[derive(Default)]
pub struct ItemModData {
	tables: RefCell<HashMap<ItemId, Table>>,
}

impl ItemModData {
	/// The table of `item`; a new item's table starts with `defaults` (name and value text as the script wrote it).
	pub fn table_of(
		&self,
		lua: &Lua,
		item: ItemId,
		defaults: &[(&'static str, String)],
	) -> Result<Table, Exception> {
		if let Some(table) = self.tables.borrow().get(&item) {
			return Ok(table.clone());
		}
		let table = lua.create_table();
		for (name, text) in defaults {
			table.set_str(name, &default_value(text)).map_err(|e| fail(e.to_string()))?;
		}
		self.tables.borrow_mut().insert(item, table.clone());
		Ok(table)
	}
}

/// A default's text as a Lua value: a number when the text is one (`1.0` is the number 1), else the text.
fn default_value(text: &str) -> Value {
	match text.trim().parse::<f64>() {
		Ok(number) => Value::Number(number),
		Err(_) => Value::text(text),
	}
}
