//! The class metatables that are not just `{ __index = methods }` (spec surface S3, bridge M8): the string, random and
//! coroutine entries carry their functions in the metatable itself, the vector entry has a function `__index` and
//! the keys of a restricted array, and the stack entry also has `__newindex`. The list gives each entry's key names;
//! this module makes the metatable have exactly those keys.

use pz_lua::{Lua, LuaError, Table, Value};

use crate::logic::install::{Installed, placeholder_function_value};
use crate::logic::stubs::PlaceholderStyle;
use crate::logic::surface::{ClassEntry, SurfaceList};

const INDEX_KEY: &str = "__index";
const RESTRICTED_KEY: &str = "__metatable";
const RESTRICTED_TEXT: &str = "restricted";
/// The global that names the vector entry's table (spec boot-values B5).
const ARRAY_GLOBAL: &str = "array";
const CLASS_HOOKS: &str = "__classmetatables";
/// Library tables whose functions the metatable of the same-named class carries.
const LIBRARY_TABLES: [&str; 2] = ["string", "coroutine"];

/// Gives each special class its metatable shape. Classes with the plain shape are left alone.
pub(crate) fn apply_metatable_oddities(
	lua: &Lua,
	surface: &SurfaceList,
	installed: &Installed,
) -> Result<(), LuaError> {
	let Value::Table(hooks) = lua.globals().get_str(CLASS_HOOKS)? else {
		return Ok(());
	};
	for entry in surface.classes.iter().filter(|e| is_special(e)) {
		let Some(class) = installed.classes.iter().find(|c| c.long_name == entry.long_name) else {
			continue;
		};
		if let Value::Table(metatable) = hooks.get(&Value::Class(class.id))? {
			reshape(lua, &metatable, entry)?;
		}
	}
	Ok(())
}

fn is_special(entry: &ClassEntry) -> bool {
	entry.meta_keys.iter().any(|key| key != INDEX_KEY)
}

fn reshape(
	lua: &Lua,
	metatable: &Table,
	entry: &ClassEntry,
) -> Result<(), LuaError> {
	let label = |key: &str| format!("{}.{key}", entry.long_name);
	for key in entry.meta_keys.iter().filter(|key| *key != INDEX_KEY) {
		let value = match key.as_str() {
			RESTRICTED_KEY => Value::text(RESTRICTED_TEXT),
			_ => match library_function(lua, key)? {
				Some(function) => function,
				None => placeholder_function_value(lua, &label(key), &PlaceholderStyle::Failing)?,
			},
		};
		metatable.set_str(key, &value)?;
	}
	if entry.index_type == "function" {
		metatable.set_str(
			INDEX_KEY,
			&placeholder_function_value(lua, &label(INDEX_KEY), &PlaceholderStyle::Failing)?,
		)?;
		lua.globals().set_str(ARRAY_GLOBAL, &Value::Table(metatable.clone()))?;
	} else if entry.methods.iter().any(|m| m == INDEX_KEY) {
		metatable.set_str(INDEX_KEY, &Value::Table(metatable.clone()))?;
	}
	Ok(())
}

/// The function of that name in the string or coroutine library, if there is one.
fn library_function(
	lua: &Lua,
	name: &str,
) -> Result<Option<Value>, LuaError> {
	for library in LIBRARY_TABLES {
		if let Value::Table(table) = lua.globals().get_str(library)? {
			let function = table.get_str(name)?;
			if matches!(function, Value::Function(_)) {
				return Ok(Some(function));
			}
		}
	}
	Ok(None)
}
