//! The accept functions of containers (spec/sim/items-containers.md R7, spec/sim/tunable-constants.md T8): a container script names one as a path into the
//! Lua tables (`AcceptItemFunction.KeyRing`). Each name is looked up the first time a container asks for it and the answer is kept, so a mod that replaces a
//! function before the first question is obeyed and one that replaces it afterwards is not.

use std::cell::RefCell;
use std::collections::HashMap;

use pz_lua::{Function, Lua, Value};

/// The functions found by name, and the names that name no function.
#[derive(Default)]
pub struct AcceptFunctions {
	found: RefCell<HashMap<String, Option<Function>>>,
}

impl AcceptFunctions {
	/// The function the dotted path names, looked up at the first ask; none when the path leads to no function.
	pub fn function(
		&self,
		lua: &Lua,
		path: &str,
	) -> Option<Function> {
		if let Some(known) = self.found.borrow().get(path) {
			return known.clone();
		}
		let function = look_up(lua, path);
		self.found.borrow_mut().insert(path.to_owned(), function.clone());
		function
	}
}

/// Walks the path from the globals, one name at a time.
fn look_up(
	lua: &Lua,
	path: &str,
) -> Option<Function> {
	let mut names = path.split('.');
	let mut current = Value::Table(lua.globals());
	for name in &mut names {
		let Value::Table(table) = &current else {
			return None;
		};
		current = table.get_str(name).ok()?;
	}
	match current {
		Value::Function(function) => Some(function),
		_ => None,
	}
}

#[cfg(test)]
mod tests {
	use pz_lua::LuaOptions;

	use super::*;

	fn lua_with(source: &str) -> Lua {
		let lua = Lua::new(LuaOptions::default()).expect("the VM starts");
		lua.exec(source, "=accept").expect("the source runs");
		lua
	}

	fn answer(function: &Function) -> bool {
		let result = function.call(&[Value::Nil, Value::Nil]).expect("the function runs");
		result.first().and_then(Value::as_bool).unwrap_or(false)
	}

	#[test]
	fn a_function_replaced_before_its_first_use_is_the_one_found() {
		let lua = lua_with("AcceptItemFunction = { KeyRing = function() return false end }");
		lua.exec("AcceptItemFunction.KeyRing = function() return true end", "=replace")
			.expect("replaced");
		let found = AcceptFunctions::default().function(&lua, "AcceptItemFunction.KeyRing");
		assert!(answer(&found.expect("a function"),));
	}

	#[test]
	fn a_function_replaced_after_its_first_use_is_not_asked_again() {
		let lua = lua_with("AcceptItemFunction = { KeyRing = function() return false end }");
		let functions = AcceptFunctions::default();
		functions.function(&lua, "AcceptItemFunction.KeyRing");
		lua.exec("AcceptItemFunction.KeyRing = function() return true end", "=replace")
			.expect("replaced");
		let found = functions.function(&lua, "AcceptItemFunction.KeyRing");
		assert!(!answer(&found.expect("a function"),));
	}

	#[test]
	fn a_path_that_leads_to_no_function_finds_none() {
		let lua = lua_with("AcceptItemFunction = { Wallet = 3 }");
		let functions = AcceptFunctions::default();
		assert!(functions.function(&lua, "AcceptItemFunction.Wallet").is_none());
		assert!(functions.function(&lua, "AcceptItemFunction.Missing.Deeper").is_none());
		assert!(functions.function(&lua, "Nowhere.KeyRing").is_none());
	}
}
