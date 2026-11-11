//! The members of an enum-like class table (`JoypadButton.A`) as the Lua holds them: the objects the class table was installed with, found by
//! name, so a function that hands out members hands out the very objects the table has.

use pz_lua::{Exception, Lua, Return, Value};

use super::ClientState;
use super::class_constants::text_of_object;
use super::state_class::Cx;

/// The member of the global class table `table` called `name`, or nil.
pub fn member(
	lua: &Lua,
	table: &str,
	name: &str,
) -> Return {
	let Ok(Value::Table(class_table)) = lua.globals().get_str(table) else {
		return Return::Null;
	};
	match class_table.get_str(name) {
		Ok(value @ Value::Object(_)) => Return::Value(value),
		_ => Return::Null,
	}
}

/// The members called `names`, in that order, as a Lua array.
pub fn members(
	lua: &Lua,
	table: &str,
	names: &[&str],
) -> Return {
	Return::Array(names.iter().map(|name| member(lua, table, name)).collect())
}

/// The name of the member the method was called on.
pub fn this_name(
	c: &Cx<'_, '_, ClientState>,
	class_name: &str,
) -> Result<String, Exception> {
	let bits =
		c.call().this.ok_or_else(|| Exception("a method was called without an object".into()))?;
	text_of_object(c.lua(), bits, class_name)
		.ok_or_else(|| Exception("the object has no name".to_string()))
}

/// The name of the member given as argument `index`, when it is one.
pub fn argument_name(
	c: &Cx<'_, '_, ClientState>,
	index: usize,
) -> Option<String> {
	c.constant_text(index)
}
