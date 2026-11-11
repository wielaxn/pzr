//! `copyTable`, the table copy the shipped Lua uses to build its definitions from one another.

use pz_lua::{
	Call, Exception, Lua, LuaError, MethodDef, Overload, ParamType, Return, Value, engine_script,
};

const COPY_TABLE_SCRIPT: &str = engine_script(include_str!("../../../lua/copy_table.lua"));

/// Registers `copyTable(source)` and `copyTable(destination, source)` (spec boot-values B6).
pub(super) fn install_copy_table(lua: &Lua) -> Result<(), LuaError> {
	let Some(Value::Function(copy)) =
		lua.eval(COPY_TABLE_SCRIPT, "=copy-table")?.into_iter().next()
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
		let results =
			copy.call(&arguments).map_err(|error| Exception(error.message().to_string()))?;
		Ok(Return::Value(results.into_iter().next().unwrap_or(Value::Nil)))
	};
	let method = MethodDef {
		name: "copyTable".to_string(),
		overloads: vec![
			Overload::new(&[ParamType::LuaTable], "KahluaTable", run.clone()),
			Overload::new(&[ParamType::LuaTable, ParamType::LuaTable], "KahluaTable", run),
		],
	};
	lua.register_global_function(method)
}
