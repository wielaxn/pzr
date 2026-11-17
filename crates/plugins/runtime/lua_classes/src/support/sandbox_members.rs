//! The members of the sandbox options object that the option screens call (spec/ui/core-and-misc-api.md N7, N8; spec/data/sandbox-options.md V1 to V3):
//! the derived reads, `resetToDefault`, `set`, `toLua` and `loadGameFile`, which copies the values of a preset file of the install.

use pz_lua::{Exception, ParamType, Return, Table, Value};

use super::builder::{ClassBuilder, Ctx};
use super::host::fail;
use super::option_classes::{
	Set, publish_sandbox_vars, rebuild_rule_options, with_set, with_set_mut,
};
use super::options::{OptionKind, OptionSet, OptionValue};
use super::params::{INT, class};
use super::sandbox_files::{
	read_preset, read_server_file, valid_preset_name, write_preset, write_server_file,
};
use super::shutoff_draw::{Service, shutoff_day};
use super::target::Target;

/// The options the screens read by name.
const ALL_CLOTHES_UNLOCKED: &str = "AllClothesUnlocked";
const TIME_SINCE_APO: &str = "TimeSinceApo";
/// Where the installed presets are, below the install, and the ending of their files.
const PRESET_FOLDER: &str = "media/lua/shared/Sandbox";
const PRESET_ENDING: &str = ".lua";

/// Adds the members to the class of the sandbox options object.
pub fn with_sandbox_members(builder: ClassBuilder) -> ClassBuilder {
	builder
		.method("getAllClothesUnlocked", &[], "boolean", |c| {
			Ok(Return::Bool(flag_of(c, ALL_CLOTHES_UNLOCKED)))
		})
		.method("getTimeSinceApo", &[], "int", |c| Ok(Return::Int(whole_of(c, TIME_SINCE_APO))))
		.method("isUnstableScriptNameSpam", &[], "boolean", |_| Ok(Return::Bool(false)))
		.method("resetToDefault", &[], "void", |c| {
			if reset_to_default(c) {
				rebuild_rule_options(c.host)?;
			}
			Ok(Return::Void)
		})
		.method("toLua", &[], "void", |c| {
			publish_sandbox_vars(c)?;
			Ok(Return::Void)
		})
		.method("set", &[ParamType::Text, ParamType::Object], "void", |c| {
			if set_from_lua(c)? {
				rebuild_rule_options(c.host)?;
			}
			Ok(Return::Void)
		})
		.method("copyValuesFrom", &[class("SandboxOptions")], "void", |c| {
			if copy_values_from(c)? {
				rebuild_rule_options(c.host)?;
			}
			Ok(Return::Void)
		})
		.method("randomWaterShut", &[INT], "int", |c| {
			Ok(Return::Int(draw_shutoff(c, Service::Water)))
		})
		.method("randomElectricityShut", &[INT], "int", |c| {
			Ok(Return::Int(draw_shutoff(c, Service::Electricity)))
		})
		.method("savePresetFile", &[ParamType::Text], "boolean", |c| {
			let name = c.text(0)?.to_owned();
			let Some(cache) = cache_folder(c) else {
				return Ok(Return::Bool(false));
			};
			Ok(Return::Bool(with_set(c, Set::Sandbox, |options| write_preset(&cache, &name, options))))
		})
		.method("loadPresetFile", &[ParamType::Text], "boolean", |c| {
			let name = c.text(0)?.to_owned();
			let Some(cache) = cache_folder(c) else {
				return Ok(Return::Bool(false));
			};
			let mut loaded = false;
			let own = with_set_mut(c, Set::Sandbox, |options| {
				loaded = read_preset(&cache, &name, options);
			});
			if own && loaded {
				rebuild_rule_options(c.host)?;
			}
			Ok(Return::Bool(loaded))
		})
		.method("saveServerLuaFile", &[ParamType::Text], "boolean", |c| {
			let server = c.text(0)?.to_owned();
			let Some(cache) = cache_folder(c) else {
				return Ok(Return::Bool(false));
			};
			Ok(Return::Bool(with_set(c, Set::Sandbox, |options| {
				write_server_file(&cache, &server, options)
			})))
		})
		.method("loadServerLuaFile", &[ParamType::Text], "boolean", |c| {
			let server = c.text(0)?.to_owned();
			let Some(cache) = cache_folder(c) else {
				return Ok(Return::Bool(false));
			};
			let mut loaded = false;
			let own = with_set_mut(c, Set::Sandbox, |options| {
				loaded = read_server_file(&cache, &server, options);
			});
			if own && loaded {
				rebuild_rule_options(c.host)?;
			}
			Ok(Return::Bool(loaded))
		})
		.static_fn("isValidPresetName", &[ParamType::Text], "boolean", |c| {
			Ok(Return::Bool(valid_preset_name(c.text(0)?)))
		})
		.method("loadGameFile", &[ParamType::Text], "boolean", |c| {
			let (loaded, own) = load_preset(c)?;
			if own {
				rebuild_rule_options(c.host)?;
			}
			Ok(Return::Bool(loaded))
		})
}

/// The cache folder the preset and server files live in; none for a host with no cache folder.
fn cache_folder(c: &Ctx<'_, '_>) -> Option<std::path::PathBuf> {
	c.host.client().cache_dir.borrow().clone()
}

fn flag_of(
	c: &Ctx<'_, '_>,
	name: &str,
) -> bool {
	with_set(c, Set::Sandbox, |options| {
		options.find(name).is_some_and(|at| options.value(at) == &OptionValue::Flag(true))
	})
}

fn whole_of(
	c: &Ctx<'_, '_>,
	name: &str,
) -> i64 {
	with_set(c, Set::Sandbox, |options| match options.find(name).map(|at| options.value(at)) {
		Some(OptionValue::Number(number)) => *number as i64,
		_ => 0,
	})
}

/// Whether the call changed the process's own options, which the rules read; a separate copy changes alone.
fn reset_to_default(c: &Ctx<'_, '_>) -> bool {
	with_set_mut(c, Set::Sandbox, |options| {
		for at in 0..options.len() {
			let default = options.spec(at).default.clone();
			options.set_value(at, default);
		}
	})
}

/// `copyValuesFrom(other)` (V5): every option takes the value of the option with the same index in `other`, which may be the process's own options or
/// one made by `SandboxOptions.new()`; nil is refused. True when the process's own options changed.
fn copy_values_from(c: &Ctx<'_, '_>) -> Result<bool, Exception> {
	let source: Vec<OptionValue> = match c.target_arg(0)? {
		Some(Target::SandboxOptions) => values_of(&c.host.options().sandbox),
		Some(Target::SandboxCopy(copy)) => values_of(&c.host.options().copies[copy as usize]),
		_ => return Err(fail("argument 1 is not a sandbox options object")),
	};
	Ok(with_set_mut(c, Set::Sandbox, |options| {
		for (at, value) in source.into_iter().enumerate().take(options.len()) {
			options.set_value(at, value);
		}
	}))
}

fn values_of(options: &OptionSet) -> Vec<OptionValue> {
	(0..options.len()).map(|at| options.value(at).clone()).collect()
}

/// `randomWaterShut(choice)` and `randomElectricityShut(choice)` (N9): the day drawn for the sandbox choice.
fn draw_shutoff(
	c: &Ctx<'_, '_>,
	service: Service,
) -> i64 {
	shutoff_day(service, c.int(0), c.host.next_fraction())
}

/// `set(name, value)` (V3): an unknown name is an error; the value is read the way the option's kind reads a Lua value. True when the process's own options
/// changed.
fn set_from_lua(c: &Ctx<'_, '_>) -> Result<bool, Exception> {
	let name = c.text(0)?.to_owned();
	let at = with_set(c, Set::Sandbox, |options| options.find(&name))
		.ok_or_else(|| fail(format!("unknown SandboxOption \"{name}\"")))?;
	let kind = with_set(c, Set::Sandbox, |options| options.spec(at).kind);
	let Some(value) = c.value_arg(1).and_then(|value| value_for_kind(&value, kind)) else {
		return Ok(false);
	};
	Ok(with_set_mut(c, Set::Sandbox, |options| store_checked(options, at, value)))
}

/// The option value a Lua value stands for in an option of this kind (V3); none when the kind ignores that Lua value.
fn value_for_kind(
	value: &Value,
	kind: OptionKind,
) -> Option<OptionValue> {
	match (kind, value) {
		(OptionKind::Boolean, Value::Bool(flag)) => Some(OptionValue::Flag(*flag)),
		(OptionKind::Boolean, Value::Number(number)) => Some(OptionValue::Flag(*number != 0.0)),
		(OptionKind::Boolean, Value::Str(_)) => {
			boolean_word(value.as_text()?.as_str()).map(OptionValue::Flag)
		}
		(OptionKind::Choice | OptionKind::Whole, Value::Number(number)) => {
			Some(OptionValue::Number(number.trunc()))
		}
		(OptionKind::Decimal, Value::Number(number)) => Some(OptionValue::Number(*number)),
		(OptionKind::Text | OptionKind::Paragraph, Value::Str(_)) => {
			Some(OptionValue::Text(value.as_text()?))
		}
		(OptionKind::Choice | OptionKind::Whole | OptionKind::Decimal, Value::Str(_)) => {
			let number: f64 = value.as_text()?.trim().parse().ok()?;
			let cut = if kind == OptionKind::Decimal {
				number
			} else {
				number.trunc()
			};
			Some(OptionValue::Number(cut))
		}
		_ => None,
	}
}

fn boolean_word(text: &str) -> Option<bool> {
	match text.to_ascii_lowercase().as_str() {
		"true" | "1" => Some(true),
		"false" | "0" => Some(false),
		_ => None,
	}
}

/// Stores a value unless it is outside the option's range (V2: an error never changes the value).
fn store_checked(
	options: &mut OptionSet,
	at: usize,
	value: OptionValue,
) {
	let in_range = match (&value, options.spec(at).range) {
		(OptionValue::Number(number), Some((min, max))) => (min..=max).contains(number),
		_ => true,
	};
	if in_range {
		options.set_value(at, value);
	}
}

/// `loadGameFile(name)` (N8): runs the preset file of the install and copies every value it returns into the options. A preset that is not there
/// is not an error and changes nothing; a file that does not return a table, or fails, answers false. The second answer says whether the process's own
/// options changed.
fn load_preset(c: &Ctx<'_, '_>) -> Result<(bool, bool), Exception> {
	let name = c.text(0)?;
	let Some(install) = c.host.client().install.borrow().clone() else {
		return Ok((true, false));
	};
	let path = install.join(PRESET_FOLDER).join(format!("{name}{PRESET_ENDING}"));
	let Ok(source) = std::fs::read_to_string(&path) else {
		return Ok((true, false));
	};
	let returned = c.lua().eval(&source, &format!("={name}"));
	let Some(Value::Table(values)) = returned.ok().and_then(|values| values.into_iter().next())
	else {
		return Ok((false, false));
	};
	Ok((true, copy_values(c, &values)))
}

/// Gives every option the value the preset table holds for it, under its own table for the options that live in one (`ZombieLore.Speed`). True when the
/// process's own options changed.
fn copy_values(
	c: &Ctx<'_, '_>,
	values: &Table,
) -> bool {
	let specs: Vec<(String, String, OptionKind)> = with_set(c, Set::Sandbox, |options| {
		(0..options.len())
			.map(|at| {
				let spec = options.spec(at);
				(spec.name.clone(), spec.table.clone(), spec.kind)
			})
			.collect()
	});
	let mut changed_own = false;
	for (at, (name, table, kind)) in specs.into_iter().enumerate() {
		let short = name.rsplit('.').next().unwrap_or_default();
		let holder = if table.is_empty() {
			Some(values.clone())
		} else {
			match values.get_str(&table) {
				Ok(Value::Table(inner)) => Some(inner),
				_ => None,
			}
		};
		let found = holder.and_then(|holder| holder.get_str(short).ok());
		if let Some(value) = found.and_then(|value| value_for_kind(&value, kind)) {
			changed_own =
				with_set_mut(c, Set::Sandbox, |options| store_checked(options, at, value));
		}
	}
	changed_own
}
