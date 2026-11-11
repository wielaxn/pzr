//! Reading the make-up table the shipped Lua defines (`MakeUpDefinitions.makeup`: a list of tables with `name`, `category` and `item`). The engine
//! only reads it; it holds no make-up of its own. spec: render.models.materials.001 MM20, MM30.

use pz_actors::looks::dressing::make_up::MakeUpDefinition;
use pz_lua::{Lua, Table, Value};

/// The global table of the shipped Lua that holds the make-up.
const MAKE_UP_TABLE: &str = "MakeUpDefinitions";
const MAKE_UP_LIST: &str = "makeup";

/// The make-up of the table, in its order. A missing table gives an empty list, an entry without a name or an item is left out.
pub fn read_make_up_definitions(lua: &Lua) -> Vec<MakeUpDefinition> {
	let Some(list) = lua
		.globals()
		.get_str(MAKE_UP_TABLE)
		.ok()
		.and_then(table_of)
		.and_then(|all| all.get_str(MAKE_UP_LIST).ok())
		.and_then(table_of)
	else {
		return Vec::new();
	};
	(1..)
		.map_while(|position| list.get(&Value::Number(f64::from(position))).ok().and_then(table_of))
		.filter_map(|entry| definition_of(&entry))
		.collect()
}

fn table_of(value: Value) -> Option<Table> {
	match value {
		Value::Table(table) => Some(table),
		_ => None,
	}
}

fn definition_of(entry: &Table) -> Option<MakeUpDefinition> {
	let text = |key: &str| entry.get_str(key).ok().and_then(|value| value.as_text());
	Some(MakeUpDefinition {
		name: text("name")?,
		category: text("category").unwrap_or_default(),
		item: text("item")?,
	})
}
