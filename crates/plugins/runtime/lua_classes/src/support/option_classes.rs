//! The makers of `SandboxOptions` and `ServerOptions` and of their option objects (spec oracle-capabilities O10): a script reads
//! and writes the value through the option object, and the rules read what it says. The class files call these with the set and
//! the kind they stand for.

use std::rc::Rc;

use pz_actors::SimOptions;
use pz_lua::{ClassDef, Exception, ParamType, Return, Value};

use super::builder::{ClassBuilder, Ctx};
use super::client::csv_list::split_csv_list;
use super::host::{Host, fail};
use super::options::{OptionKind, OptionSet, OptionValue};
use super::sandbox_members::with_sandbox_members;
use super::target::Target;
use super::world_calls::WorldCalls;

/// The start of the translation keys of a server option (`UI_ServerOption_<name>`, with `_tooltip` and `_option<i>` after it).
const SERVER_NAME_KEY_PREFIX: &str = "UI_ServerOption_";
const VALUE_KEY_MIDDLE: &str = "_option";
const TOOLTIP_SUFFIX: &str = "_tooltip";
/// The options of this table keep their long text under `_help` (spec/data/sandbox-options.md T5).
const ZOMBIE_CONFIG_TABLE: &str = "ZombieConfig";
const HELP_SUFFIX: &str = "_help";

/// The global table the sandbox options are published in.
const SANDBOX_VARS: &str = "SandboxVars";

/// Which of the two option sets an object belongs to.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Set {
	Sandbox,
	Server,
}

/// The class of the sandbox option object of this kind.
pub fn sandbox_option_class(kind: OptionKind) -> &'static str {
	match kind {
		OptionKind::Boolean => "BooleanSandboxOption",
		OptionKind::Choice => "EnumSandboxOption",
		OptionKind::Whole => "IntegerSandboxOption",
		OptionKind::Decimal => "DoubleSandboxOption",
		OptionKind::Text | OptionKind::Paragraph => "StringSandboxOption",
	}
}

/// The class of the server option object of this kind (a choice is a whole number there).
pub fn server_option_class(kind: OptionKind) -> &'static str {
	match kind {
		OptionKind::Boolean => "BooleanServerOption",
		OptionKind::Choice | OptionKind::Whole => "IntegerServerOption",
		OptionKind::Decimal => "DoubleServerOption",
		OptionKind::Text => "StringServerOption",
		OptionKind::Paragraph => "TextServerOption",
	}
}

pub fn option_set(
	host: &Rc<Host>,
	set: Set,
) -> ClassDef {
	let (name, long_name) = match set {
		Set::Sandbox => ("SandboxOptions", "zombie.SandboxOptions"),
		Set::Server => ("ServerOptions", "zombie.network.ServerOptions"),
	};
	let option_target = move |c: &Ctx<'_, '_>, at: usize| match (set, copy_of_this(c)) {
		(Set::Sandbox, Some(copy)) => Target::SandboxCopyOption(copy, at as u32),
		(Set::Sandbox, None) => Target::SandboxOption(at as u32),
		(Set::Server, _) => Target::ServerOption(at as u32),
	};
	let sets = ClassBuilder::new(host, name, long_name)
		.method("getOptionByName", &[ParamType::Text], "Object", move |c| {
			let name = c.text(0)?;
			let at = with_set(c, set, |options| options.find(name));
			super::builder::object_or_nil(c.host, at.map(|at| option_target(c, at)))
		})
		.method("getNumOptions", &[], "int", move |c| {
			Ok(Return::Int(with_set(c, set, |options| options.len()) as i64))
		})
		.method("getOptionByIndex", &[ParamType::Int], "Object", move |c| {
			let at = usize::try_from(c.int(0)).ok();
			let in_range = at.filter(|&at| at < with_set(c, set, |options| options.len()));
			super::builder::object_or_nil(c.host, in_range.map(|at| option_target(c, at)))
		});
	match set {
		Set::Sandbox => with_sandbox_members(start_settings(sets))
			.constructor(&[], |c| {
				let copy = c.host.options_mut().new_copy();
				super::builder::object_or_nil(c.host, Some(Target::SandboxCopy(copy)))
			})
			.build(),
		// pzr:dev D116 `ServerOptions.new()` hands out the one server options object of the process, not a separate copy
		Set::Server => sets
			.constructor(&[], |c| {
				super::builder::object_or_nil(c.host, Some(Target::ServerOptions))
			})
			.build(),
	}
}

/// K1: `applySettings` puts the start options (the start fields and the day length) into the game clock. The date and
/// the time of day follow at the clock's `init`.
fn start_settings(b: ClassBuilder) -> ClassBuilder {
	b.method("applySettings", &[], "void", |c| {
		let options = c.host.options();
		c.host.world_mut()?.clock_mut().apply_start_options(&*options);
		Ok(Return::Void)
	})
	.method("initSandboxVars", &[], "void", |c| {
		publish_sandbox_vars(c)?;
		Ok(Return::Void)
	})
}

/// `initSandboxVars`: every sandbox option's value goes into the global `SandboxVars` table (a named table for the options that live in one),
/// which is made when the Lua has none; keys the Lua put there stay (spec/data/sandbox-options.md, Lua-visible API).
pub(super) fn publish_sandbox_vars(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	let lua = c.lua();
	let globals = lua.globals();
	let vars = match globals.get_str(SANDBOX_VARS).map_err(fail)? {
		Value::Table(table) => table,
		_ => {
			let table = lua.create_table();
			globals.set_str(SANDBOX_VARS, &Value::Table(table.clone())).map_err(fail)?;
			table
		}
	};
	let options = c.host.options();
	for at in 0..options.sandbox.len() {
		let spec = options.sandbox.spec(at);
		let holder = if spec.table.is_empty() {
			vars.clone()
		} else {
			named_table(lua, &vars, &spec.table)?
		};
		let value = lua_value(options.sandbox.value(at));
		holder.set_str(&spec.name, &value).map_err(fail)?;
	}
	Ok(())
}

/// The table `name` inside `parent`, made when it is missing.
fn named_table(
	lua: &pz_lua::Lua,
	parent: &pz_lua::Table,
	name: &str,
) -> Result<pz_lua::Table, Exception> {
	if let Value::Table(table) = parent.get_str(name).map_err(fail)? {
		return Ok(table);
	}
	let table = lua.create_table();
	parent.set_str(name, &Value::Table(table.clone())).map_err(fail)?;
	Ok(table)
}

fn lua_value(value: &OptionValue) -> Value {
	match value {
		OptionValue::Flag(flag) => Value::Bool(*flag),
		OptionValue::Number(number) => Value::Number(*number),
		OptionValue::Text(text) => Value::text(text),
	}
}

/// The option the call was made on.
fn this_option(c: &Ctx<'_, '_>) -> Result<(Set, usize), Exception> {
	match c.this()? {
		Target::SandboxOption(at) | Target::SandboxCopyOption(_, at) => {
			Ok((Set::Sandbox, at as usize))
		}
		Target::ServerOption(at) => Ok((Set::Server, at as usize)),
		_ => Err(fail("not an option")),
	}
}

pub fn option_class(
	host: &Rc<Host>,
	set: Set,
	kind: OptionKind,
) -> ClassDef {
	let name = match set {
		Set::Sandbox => sandbox_option_class(kind),
		Set::Server => server_option_class(kind),
	};
	let long_name = match set {
		Set::Sandbox => format!("zombie.SandboxOptions${name}"),
		Set::Server => format!("zombie.network.ServerOptions${name}"),
	};
	let value_type = match kind {
		OptionKind::Boolean => ParamType::Boolean,
		OptionKind::Choice | OptionKind::Whole => ParamType::Int,
		OptionKind::Decimal => ParamType::Double,
		OptionKind::Text | OptionKind::Paragraph => ParamType::Text,
	};
	let option = ClassBuilder::new(host, name, &long_name)
		.method("getName", &[], "String", |c| {
			let (set, at) = this_option(c)?;
			Ok(Return::Text(with_set(c, set, |s| s.spec(at).name.clone())))
		})
		.method("getValue", &[], "Object", move |c| {
			let (set, at) = this_option(c)?;
			Ok(value_return(with_set(c, set, |s| s.value(at).clone()), kind))
		})
		.method("getNumValues", &[], "int", |c| {
			let (set, at) = this_option(c)?;
			Ok(Return::Int(i64::from(with_set(c, set, |s| s.spec(at).choice_count))))
		})
		.method("getType", &[], "String", move |c| {
			let (set, _) = this_option(c)?;
			Ok(Return::Text(type_word(set, kind).to_string()))
		})
		.method("getValueAsString", &[], "String", move |c| {
			let (set, at) = this_option(c)?;
			Ok(Return::Text(value_text(&with_set(c, set, |s| s.value(at).clone()), kind)))
		})
		.method("isCustom", &[], "boolean", |_| Ok(Return::Bool(false)))
		.method("getPageName", &[], "String", |c| {
			let (set, at) = this_option(c)?;
			let page = with_set(c, set, |s| s.spec(at).page.clone());
			Ok(if page.is_empty() {
				Return::Null
			} else {
				Return::Text(page)
			})
		})
		.method("getShortName", &[], "String", |c| {
			let (set, at) = this_option(c)?;
			let name = with_set(c, set, |s| s.spec(at).name.clone());
			Ok(Return::Text(name.rsplit('.').next().unwrap_or_default().to_owned()))
		})
		.method("getTableName", &[], "String", |c| {
			let (set, at) = this_option(c)?;
			let table = with_set(c, set, |s| s.spec(at).table.clone());
			Ok(if table.is_empty() {
				Return::Null
			} else {
				Return::Text(table)
			})
		})
		.method("getTranslatedName", &[], "String", |c| {
			let (set, at) = this_option(c)?;
			let spec = with_set(c, set, |s| s.spec(at).clone());
			Ok(Return::Text(translated_name(c, set, &spec)))
		})
		.method("getTooltip", &[], "String", |c| {
			let (set, at) = this_option(c)?;
			let spec = with_set(c, set, |s| s.spec(at).clone());
			Ok(tooltip(c, set, &spec).map_or(Return::Null, Return::Text))
		})
		.method("getValueTranslationByIndex", &[ParamType::Int], "String", |c| {
			let (set, at) = this_option(c)?;
			let spec = with_set(c, set, |s| s.spec(at).clone());
			Ok(Return::Text(value_translation(c, set, &spec, c.int(0))))
		})
		.method("asConfigOption", &[], "ConfigOption", |c| {
			super::builder::object_or_nil(c.host, Some(c.this()?))
		})
		.method("getDefaultValue", &[], "Object", move |c| {
			let (set, at) = this_option(c)?;
			Ok(value_return(with_set(c, set, |s| s.spec(at).default.clone()), kind))
		})
		.method("setValue", &[value_type], "void", move |c| {
			let (set, at) = this_option(c)?;
			let value = written_value(c, kind)?;
			if with_set_mut(c, set, |options| options.set_value(at, value)) {
				rebuild_rule_options(c.host)?;
			}
			Ok(Return::Void)
		});
	with_split_csv_list(option, kind).build()
}

/// A text option's `getSplitCSVList`: the set of the comma-separated words of its value (spec/ui/core-and-misc-api.md N7).
fn with_split_csv_list(
	option: ClassBuilder,
	kind: OptionKind,
) -> ClassBuilder {
	if !matches!(kind, OptionKind::Text | OptionKind::Paragraph) {
		return option;
	}
	option.method("getSplitCSVList", &[], "HashSet", |c| {
		let (set, at) = this_option(c)?;
		let value = with_set(c, set, |s| s.value(at).clone());
		let OptionValue::Text(text) = value else {
			return Ok(Return::Null);
		};
		let words = split_csv_list(&text).iter().map(|word| Value::text(word)).collect();
		Ok(c.host.client().lists.make("HashSet", words))
	})
}

/// The translation key of an option's name: the sandbox table names it; a server option's is `UI_ServerOption_<name>`.
fn name_key(
	set: Set,
	spec: &super::options::OptionSpec,
) -> String {
	match set {
		Set::Sandbox => spec.name_key.clone(),
		Set::Server => format!("{SERVER_NAME_KEY_PREFIX}{}", spec.name),
	}
}

/// `getTranslatedName`: the text of the name key, the key itself when no text exists (spec/data/sandbox-options.md T5).
fn translated_name(
	c: &Ctx<'_, '_>,
	set: Set,
	spec: &super::options::OptionSpec,
) -> String {
	let key = name_key(set, spec);
	text_of(c, &key).unwrap_or(key)
}

fn text_of(
	c: &Ctx<'_, '_>,
	key: &str,
) -> Option<String> {
	c.host.client().texts.borrow().get_text_or_null(key, &[])
}

/// `getTooltip` (T5): the tooltip text, a line with the range and the default for a number option, a line naming the default for a choice; nothing
/// when there is nothing to say.
fn tooltip(
	c: &Ctx<'_, '_>,
	set: Set,
	spec: &super::options::OptionSpec,
) -> Option<String> {
	let key = name_key(set, spec);
	let suffix = if spec.table == ZOMBIE_CONFIG_TABLE {
		HELP_SUFFIX
	} else {
		TOOLTIP_SUFFIX
	};
	let mut lines: Vec<String> = text_of(c, &format!("{key}{suffix}")).into_iter().collect();
	if set == Set::Sandbox {
		lines.extend(detail_line(c, set, spec));
	}
	(!lines.is_empty()).then(|| lines.join("\n"))
}

/// The line of a number or choice option that follows its tooltip text.
fn detail_line(
	c: &Ctx<'_, '_>,
	set: Set,
	spec: &super::options::OptionSpec,
) -> Option<String> {
	let OptionValue::Number(default) = spec.default else {
		return None;
	};
	match spec.kind {
		OptionKind::Whole => spec.range.map(|(min, max)| {
			format!("Min: {} Max: {} Default: {}", min as i64, max as i64, default as i64)
		}),
		OptionKind::Decimal => spec
			.range
			.map(|(min, max)| format!("Min: {min:.2} Max: {max:.2} Default: {default:.2}")),
		OptionKind::Choice => {
			Some(format!("Default = {}", value_translation(c, set, spec, default as i64)))
		}
		_ => None,
	}
}

/// The text of a choice's value `index` (1 to the number of values): the key `<value_key><index>`, the key itself when no text exists.
fn value_translation(
	c: &Ctx<'_, '_>,
	set: Set,
	spec: &super::options::OptionSpec,
	index: i64,
) -> String {
	let base = match set {
		Set::Sandbox => spec.value_key.clone(),
		Set::Server => format!("{SERVER_NAME_KEY_PREFIX}{}{VALUE_KEY_MIDDLE}", spec.name),
	};
	let key = format!("{base}{index}");
	text_of(c, &key).unwrap_or(key)
}

/// The word `getType` answers with (spec/data/sandbox-options.md, server-options.md): a choice is an `enum` among the sandbox options and a
/// whole number among the server options.
fn type_word(
	set: Set,
	kind: OptionKind,
) -> &'static str {
	match (set, kind) {
		(_, OptionKind::Boolean) => "boolean",
		(Set::Sandbox, OptionKind::Choice) => "enum",
		(_, OptionKind::Choice | OptionKind::Whole) => "integer",
		(_, OptionKind::Decimal) => "double",
		(_, OptionKind::Text) => "string",
		(_, OptionKind::Paragraph) => "text",
	}
}

/// `getValueAsString`: a number as its text, a flag as `true` or `false`; a whole number without a fraction, a decimal always with one.
fn value_text(
	value: &OptionValue,
	kind: OptionKind,
) -> String {
	match value {
		OptionValue::Flag(flag) => flag.to_string(),
		OptionValue::Number(number) if kind == OptionKind::Decimal => format!("{number:?}"),
		OptionValue::Number(number) => format!("{}", *number as i64),
		OptionValue::Text(text) => text.clone(),
	}
}

/// The separate sandbox options object (made by `SandboxOptions.new()`) the call was made on, or on one of the options of; none for the process's own.
pub(super) fn copy_of_this(c: &Ctx<'_, '_>) -> Option<u32> {
	match c.this() {
		Ok(Target::SandboxCopy(copy) | Target::SandboxCopyOption(copy, _)) => Some(copy),
		_ => None,
	}
}

/// Reads the option set the call is about: the server's, the sandbox's, or the separate copy of the sandbox's the object stands for.
pub(super) fn with_set<T>(
	c: &Ctx<'_, '_>,
	set: Set,
	read: impl Fn(&OptionSet) -> T,
) -> T {
	let options = c.host.options();
	match (set, copy_of_this(c)) {
		(Set::Sandbox, Some(copy)) => read(&options.copies[copy as usize]),
		(Set::Sandbox, None) => read(&options.sandbox),
		(Set::Server, _) => read(&options.server),
	}
}

/// Changes the option set the call is about, as [`with_set`] picks it; true when it is the process's own set (the rules read it).
pub(super) fn with_set_mut(
	c: &Ctx<'_, '_>,
	set: Set,
	write: impl FnOnce(&mut OptionSet),
) -> bool {
	let mut options = c.host.options_mut();
	match (set, copy_of_this(c)) {
		(Set::Sandbox, Some(copy)) => {
			write(&mut options.copies[copy as usize]);
			false
		}
		(Set::Sandbox, None) => {
			write(&mut options.sandbox);
			true
		}
		(Set::Server, _) => {
			write(&mut options.server);
			true
		}
	}
}

/// The value a script wrote, as the option stores it.
fn written_value(
	c: &Ctx<'_, '_>,
	kind: OptionKind,
) -> Result<OptionValue, Exception> {
	Ok(match kind {
		OptionKind::Boolean => OptionValue::Flag(c.bool(0)),
		OptionKind::Choice | OptionKind::Whole => OptionValue::Number(c.int(0) as f64),
		OptionKind::Decimal => OptionValue::Number(c.float(0)),
		OptionKind::Text | OptionKind::Paragraph => OptionValue::Text(c.text(0)?.to_owned()),
	})
}

fn value_return(
	value: OptionValue,
	kind: OptionKind,
) -> Return {
	match (value, kind) {
		(OptionValue::Flag(flag), _) => Return::Bool(flag),
		(OptionValue::Number(n), OptionKind::Decimal) => Return::Double(n),
		(OptionValue::Number(n), _) => Return::Int(n as i64),
		(OptionValue::Text(text), _) => Return::Text(text),
	}
}

/// Makes the rules read the option values as they are now.
pub(crate) fn rebuild_rule_options(host: &Host) -> Result<(), Exception> {
	let options = SimOptions::from_source(&*host.options());
	*host.world_mut()?.options_mut() = options;
	Ok(())
}
