//! Lists what a VM holds, in the file formats of the two harnesses `lua_api_surface` and `lua_boot_globals`
//! (tools/parity/lua_api_surface/README.md, tools/parity/lua_boot_globals/README.md). The lists are read back out of
//! the VM with Lua code, so they show what a mod would see, not what the installer meant to put there.

pub(crate) mod lines;
mod survey;

use pz_lua::{Lua, LuaError, Value};

use crate::logic::boot::BootReport;
use crate::logic::install::Installed;
use crate::logic::surface::{FunctionOrigin, SurfaceList};
use lines::{
	CallbackLine, ClassLine, ClassTableLine, EventLine, GlobalFunctionLine, GlobalLine, line,
};
use survey::Survey;

const CLASS_HOOKS: &str = "__classmetatables";
const EVENTS: &str = "Events";
const CLASS_KEY: &str = "class";
/// The origin given to a global function the engine did not register (the VM's own library).
const VM_LIBRARY_ORIGIN: &str = "library";
/// Nested class tables are followed this deep (the list has none deeper than two).
const MAX_NESTING: usize = 4;

/// The lines of `lua_api_surface.jsonl`: classes, class tables (nested ones with a dotted path), global functions
/// and events.
pub fn surface_lines(
	lua: &Lua,
	installed: &Installed,
	surface: &SurfaceList,
	boot: &BootReport,
) -> Result<Vec<String>, LuaError> {
	let survey = Survey::new(lua)?;
	let mut lines = class_lines(lua, &survey, installed)?;
	lines.extend(class_table_lines(lua, &survey, installed)?);
	lines.extend(global_function_lines(lua, &survey, installed, surface, boot)?);
	lines.extend(event_lines(lua, &survey)?);
	Ok(lines)
}

/// The lines of `lua_boot_globals.jsonl`: every text-named global with its type, entry count and class, and what each
/// callback name of the data scripts resolves to.
pub fn boot_global_lines(
	lua: &Lua,
	installed: &Installed,
	surface: &SurfaceList,
) -> Result<Vec<String>, LuaError> {
	let mut lines = global_lines(lua, installed)?;
	for name in &surface.callbacks {
		let found = resolve_dotted(lua, name)?;
		lines.push(line(&CallbackLine {
			kind: "callback",
			name,
			type_word: survey::type_word(&found),
		}));
	}
	Ok(lines)
}

/// One `global` line for each text-named global of the VM: its type, the number of entries of a table and the class a class table stands for.
pub fn global_lines(
	lua: &Lua,
	installed: &Installed,
) -> Result<Vec<String>, LuaError> {
	let survey = Survey::new(lua)?;
	let mut lines = Vec::new();
	for (name, value) in survey.entries(&lua.globals())? {
		let (size, class) = match &value {
			Value::Table(table) => {
				(survey.count(table)?.to_string(), class_name_of_table(table, installed)?)
			}
			_ => (String::new(), String::new()),
		};
		lines.push(line(&GlobalLine {
			kind: "global",
			name: &name,
			type_word: survey::type_word(&value),
			size: &size,
			class: &class,
		}));
	}
	Ok(lines)
}

fn class_lines(
	lua: &Lua,
	survey: &Survey,
	installed: &Installed,
) -> Result<Vec<String>, LuaError> {
	let Value::Table(hooks) = lua.globals().get_str(CLASS_HOOKS)? else {
		return Ok(Vec::new());
	};
	let mut lines = Vec::new();
	for class in &installed.classes {
		let Value::Table(hook) = hooks.get(&Value::Class(class.id))? else {
			continue;
		};
		let meta_keys = survey.names(&hook)?;
		let index = hook.get_str("__index")?;
		let methods = match &index {
			Value::Table(table) => survey.names(table)?,
			_ => Vec::new(),
		};
		lines.push(line(&ClassLine {
			kind: "class",
			class: &class.long_name,
			index_type: survey::type_word(&index),
			meta_keys: &meta_keys,
			methods: &methods,
		}));
	}
	lines.sort();
	Ok(lines)
}

fn class_table_lines(
	lua: &Lua,
	survey: &Survey,
	installed: &Installed,
) -> Result<Vec<String>, LuaError> {
	let mut lines = Vec::new();
	for (name, value) in survey.entries(&lua.globals())? {
		if let Value::Table(table) = value
			&& !table.get_str(CLASS_KEY)?.is_nil()
		{
			push_class_table(&mut lines, survey, installed, &name, &table, 0)?;
		}
	}
	lines.sort();
	Ok(lines)
}

/// One line for the table at `path`, then one for each nested class table in it.
fn push_class_table(
	lines: &mut Vec<String>,
	survey: &Survey,
	installed: &Installed,
	path: &str,
	table: &pz_lua::Table,
	depth: usize,
) -> Result<(), LuaError> {
	let entries = survey.entries(table)?;
	let members: Vec<String> = entries
		.iter()
		.map(|(name, value)| Ok(format!("{name}:{}", survey.kind_word(value)?)))
		.collect::<Result<_, LuaError>>()?;
	let mut members = members;
	members.sort_by(|a, b| member_name(a).cmp(member_name(b)));
	lines.push(line(&ClassTableLine {
		kind: "classtable",
		path,
		class: &class_name_of_table(table, installed)?,
		members: &members,
	}));
	if depth >= MAX_NESTING {
		return Ok(());
	}
	for (name, value) in entries {
		if let Value::Table(inner) = value
			&& name != CLASS_KEY
			&& !inner.get_str(CLASS_KEY)?.is_nil()
		{
			let inner_path = format!("{path}.{name}");
			push_class_table(lines, survey, installed, &inner_path, &inner, depth + 1)?;
		}
	}
	Ok(())
}

fn global_function_lines(
	lua: &Lua,
	survey: &Survey,
	installed: &Installed,
	surface: &SurfaceList,
	boot: &BootReport,
) -> Result<Vec<String>, LuaError> {
	let mut lines = Vec::new();
	for (name, value) in survey.entries(&lua.globals())? {
		if !matches!(value, Value::Function(_)) {
			continue;
		}
		let origin = function_origin(&name, installed, surface, boot);
		lines.push(line(&GlobalFunctionLine {
			kind: "global_function",
			name: &name,
			origin: &origin,
		}));
	}
	lines.sort();
	Ok(lines)
}

/// Where a global function came from: registered by the engine, defined by the shipped Lua during the boot, or part
/// of the VM's library. The library's own label (`library:BaseLib`) is only known to the list, so a library function the
/// list names takes its label from there.
fn function_origin(
	name: &str,
	installed: &Installed,
	surface: &SurfaceList,
	boot: &BootReport,
) -> String {
	if let Some((_, origin)) = installed.global_functions.iter().find(|(n, _)| n == name) {
		return origin.word();
	}
	if boot.lua_defined_functions.iter().any(|n| n == name) {
		return FunctionOrigin::ShippedLua.word();
	}
	surface
		.global_functions
		.iter()
		.find(|f| f.name == name && matches!(f.origin, FunctionOrigin::Library(_)))
		.map_or_else(|| VM_LIBRARY_ORIGIN.to_string(), |f| f.origin.word())
}

fn event_lines(
	lua: &Lua,
	survey: &Survey,
) -> Result<Vec<String>, LuaError> {
	let Value::Table(events) = lua.globals().get_str(EVENTS)? else {
		return Ok(Vec::new());
	};
	let mut lines: Vec<String> = survey
		.names(&events)?
		.iter()
		.map(|name| {
			line(&EventLine {
				kind: "event",
				name,
			})
		})
		.collect();
	lines.sort();
	Ok(lines)
}

/// The long class name a class table belongs to; empty for a table without a class.
fn class_name_of_table(
	table: &pz_lua::Table,
	installed: &Installed,
) -> Result<String, LuaError> {
	Ok(match table.get_str(CLASS_KEY)? {
		Value::Class(id) => installed.long_name_of(id).unwrap_or_default().to_string(),
		_ => String::new(),
	})
}

/// What a dotted name resolves to from the globals: nil when any step is missing or not a table.
fn resolve_dotted(
	lua: &Lua,
	dotted: &str,
) -> Result<Value, LuaError> {
	let mut current = Value::Table(lua.globals());
	for step in dotted.split('.') {
		let Value::Table(table) = &current else {
			return Ok(Value::Nil);
		};
		current = table.get_str(step)?;
	}
	Ok(current)
}

/// The name part of a `name:kind` member text; members are listed in name order (spec surface R3).
fn member_name(member: &str) -> &str {
	member.rsplit_once(':').map_or(member, |(name, _)| name)
}
