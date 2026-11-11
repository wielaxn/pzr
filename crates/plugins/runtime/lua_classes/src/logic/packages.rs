//! The tables the engine makes besides the class tables: the package tables (`java`, `zombie`, ... whose members are
//! sub-packages and the class tables again) and the small holders of functions (`Hook`, `CoopServer`, `VoiceManager`).
//! The list gives each table's members (`shape` records); a class table member is the table of the class the package
//! path names, and a function member is a placeholder until a hand-written one replaces it.

use std::collections::HashMap;

use pz_lua::{Lua, LuaError, Table, Value};

use crate::logic::install::placeholder_function_value;
use crate::logic::stubs::PlaceholderStyle;
use crate::logic::surface::{MemberKind, ShapeEntry, SurfaceList};

/// Interfaces carry this word in front of their qualified name (spec surface S1).
const INTERFACE_PREFIX: &str = "interface ";

/// Shapes whose table is made elsewhere: `array` is the vector class's own table (installed with that class).
const MADE_WITH_A_CLASS: [&str; 1] = ["array"];

/// Builds every shape of the list, shallowest first, and puts the root tables into the globals.
pub(crate) fn place_package_tables(
	lua: &Lua,
	surface: &SurfaceList,
	table_of_class: &HashMap<String, Value>,
	style: &PlaceholderStyle,
) -> Result<(), LuaError> {
	let mut shapes: Vec<&ShapeEntry> = surface
		.shapes
		.iter()
		.filter(|shape| !MADE_WITH_A_CLASS.contains(&shape.path.as_str()))
		.collect();
	shapes.sort_by_key(|shape| shape.path.matches('.').count());
	for shape in shapes {
		let table = table_at(lua, &shape.path)?;
		fill_from_shape(lua, &table, shape, table_of_class, style)?;
	}
	Ok(())
}

/// The table at a dotted path, made (and kept in its parent) when it does not exist.
fn table_at(
	lua: &Lua,
	path: &str,
) -> Result<Table, LuaError> {
	let mut current = lua.globals();
	for step in path.split('.') {
		current = child_table(lua, &current, step)?;
	}
	Ok(current)
}

fn child_table(
	lua: &Lua,
	parent: &Table,
	name: &str,
) -> Result<Table, LuaError> {
	if let Value::Table(existing) = parent.get_str(name)? {
		return Ok(existing);
	}
	let made = lua.create_table();
	parent.set_str(name, &Value::Table(made.clone()))?;
	Ok(made)
}

fn fill_from_shape(
	lua: &Lua,
	table: &Table,
	shape: &ShapeEntry,
	table_of_class: &HashMap<String, Value>,
	style: &PlaceholderStyle,
) -> Result<(), LuaError> {
	for member in &shape.members {
		match member.kind {
			MemberKind::Table => {
				child_table(lua, table, &member.name)?;
			}
			MemberKind::ClassTable => {
				let long_name = format!("{}.{}", shape.path, member.name);
				let interface_name = format!("{INTERFACE_PREFIX}{long_name}");
				let found =
					table_of_class.get(&long_name).or_else(|| table_of_class.get(&interface_name));
				if let Some(class_table) = found.filter(|t| !t.is_nil()) {
					table.set_str(&member.name, class_table)?;
				}
			}
			MemberKind::Function => {
				let label = format!("{}.{}", shape.path, member.name);
				table.set_str(&member.name, &placeholder_function_value(lua, &label, style)?)?;
			}
			_ => {}
		}
	}
	Ok(())
}
