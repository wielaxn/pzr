//! The table helpers of the engine that the shipped Lua calls as global functions (spec/ui/core-and-misc-api.md N14): `mergeTable`.

use pz_lua::{Lua, LuaError, Value};

/// The global the merge function is put in.
const MERGE_TABLE: &str = "mergeTable";
/// `mergeTable(t1, t2, ...)`: a new array with the entries 1 to `#ti` of each table in turn, a nil entry inside a table skipped and the other keys ignored.
/// An argument that is not a table is refused.
const MERGE_TABLE_SOURCE: &str = r##"
return function(...)
	local merged = {}
	for position = 1, select("#", ...) do
		local list = select(position, ...)
		if type(list) ~= "table" then
			error("mergeTable: argument " .. position .. " is not a table")
		end
		for index = 1, #list do
			local value = list[index]
			if value ~= nil then
				merged[#merged + 1] = value
			end
		end
	end
	return merged
end
"##;

/// Puts the helpers in the Lua globals.
pub fn install_table_helpers(lua: &Lua) -> Result<(), LuaError> {
	let made = lua.eval(MERGE_TABLE_SOURCE, "=mergeTable")?;
	let function = made.into_iter().next().unwrap_or(Value::Nil);
	lua.globals().set_str(MERGE_TABLE, &function)
}
