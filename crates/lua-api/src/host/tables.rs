//! `copyTable`, the table copy the shipped Lua uses to build its definitions from one another.

use pz_lua::{
	Call, Exception, Lua, LuaError, MethodDef, Overload, ParamType, Return, Value, engine_script,
};

const COPY_TABLE_SCRIPT: &str = engine_script(include_str!("../../lua/copy_table.lua"));

/// Registers `copyTable(source)` and `copyTable(destination, source)` (spec boot-values B6).
pub(super) fn install_copy_table(lua: &Lua) -> Result<(), LuaError> {
	let Some(Value::Function(copy)) = lua
		.eval(COPY_TABLE_SCRIPT, "=copy-table")?
		.into_iter()
		.next()
	else {
		return Err(LuaError::host("the copyTable script did not compile"));
	};
	let run = move |call: &mut Call<'_>| {
		let arguments: Vec<Value> = call
			.args
			.iter()
			.map(|arg| match arg {
				pz_lua::Arg::Value(value) => value.clone(),
				_ => Value::Nil,
			})
			.collect();
		let results = copy
			.call(&arguments)
			.map_err(|error| Exception(error.message().to_string()))?;
		Ok(Return::Value(
			results.into_iter().next().unwrap_or(Value::Nil),
		))
	};
	let method = MethodDef {
		name: "copyTable".to_string(),
		overloads: vec![
			Overload::new(&[ParamType::LuaTable], "KahluaTable", run.clone()),
			Overload::new(
				&[ParamType::LuaTable, ParamType::LuaTable],
				"KahluaTable",
				run,
			),
		],
	};
	lua.register_global_function(method)
}

/// The number of extra arguments `getText` takes after the key (it fills `%1` to `%4` of the text).
const GET_TEXT_FILLERS: usize = 4;

/// `getText(key, ...)`: the text of a translation key. No translation tables are loaded here, so every key gives its
/// own text, which is what the game shows for a key it does not know (spec boot-values B7).
pub(super) fn install_get_text(lua: &Lua) -> Result<(), LuaError> {
	let run = |call: &mut Call<'_>| {
		let key = call.text(0).unwrap_or_default().to_string();
		Ok(Return::Text(key))
	};
	let overloads = (0..=GET_TEXT_FILLERS)
		.map(|fillers| {
			let mut params = vec![ParamType::Text];
			params.extend(std::iter::repeat_n(ParamType::Object, fillers));
			Overload::new(&params, "String", run)
		})
		.collect();
	lua.register_global_function(MethodDef {
		name: "getText".to_string(),
		overloads,
	})
}
