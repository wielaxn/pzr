//! The sandbox values of a game being started (spec/sim/live-start.md LS7 step 4): the Lua table `SandboxVars` that the sandbox screens or the preset
//! filled becomes the values of the sandbox options, which the clock and the population read.

use pz_lua::{Lua, Table, Value};
use pz_options::SandboxVariables;

use super::host::{Host, fail};
use super::option_classes::rebuild_rule_options;
use super::options::{OptionKind, OptionSpec, OptionValue};
use pz_lua::Exception;

/// The global table the sandbox screens fill.
const SANDBOX_VARS: &str = "SandboxVars";

/// The key an option has in its table: the name after the table's (`ZombieLore.PlayerSpawnZombieRemoval` is `PlayerSpawnZombieRemoval` in `ZombieLore`).
fn key_in_table(spec: &OptionSpec) -> &str {
	spec.name.rsplit('.').next().unwrap_or(&spec.name)
}

/// The value of one option as the table holds it, in the kind of the option; none when the table has no value of a fitting kind.
fn value_in_table(
	table: &Table,
	spec: &OptionSpec,
) -> Option<OptionValue> {
	match (table.get_str(key_in_table(spec)).ok()?, spec.kind) {
		(Value::Bool(flag), OptionKind::Boolean) => Some(OptionValue::Flag(flag)),
		(Value::Number(number), OptionKind::Choice | OptionKind::Whole) => {
			Some(OptionValue::Number(number.trunc()))
		}
		(Value::Number(number), OptionKind::Decimal) => Some(OptionValue::Number(number)),
		(text @ Value::Str(_), OptionKind::Text | OptionKind::Paragraph) => {
			text.as_text().map(OptionValue::Text)
		}
		_ => None,
	}
}

/// The table an option lives in: `SandboxVars` itself, or the named table inside it (`ZombieLore`, `Map`).
fn table_of(
	vars: &Table,
	spec: &OptionSpec,
) -> Option<Table> {
	if spec.table.is_empty() {
		return Some(vars.clone());
	}
	match vars.get_str(&spec.table).ok()? {
		Value::Table(table) => Some(table),
		_ => None,
	}
}

/// Reads `SandboxVars` into the sandbox options; an option the table does not have keeps its value. Answers how many options took a value.
pub fn load_sandbox_vars(
	host: &Host,
	lua: &Lua,
) -> Result<usize, Exception> {
	let Value::Table(vars) = lua.globals().get_str(SANDBOX_VARS).map_err(fail)? else {
		return Ok(0);
	};
	let mut loaded = 0;
	{
		let mut options = host.options_mut();
		for at in 0..options.sandbox.len() {
			let spec = options.sandbox.spec(at).clone();
			let Some(value) =
				table_of(&vars, &spec).and_then(|table| value_in_table(&table, &spec))
			else {
				continue;
			};
			options.sandbox.set_value(at, value);
			loaded += 1;
		}
	}
	rebuild_rule_options(host)?;
	Ok(loaded)
}

/// The option the slice's new-game default is about: how many zombies the world holds.
const ZOMBIES_OPTION: &str = "Zombies";

// pzr:dev D350 a new game's `Zombies` is `count` (6, none, for the slice) when the screens left it at the option's default; a value the screens set stands
/// Gives the new game's `Zombies` the value the program asks for (`count`) unless the screens set it: the option still holds its default, which is the
/// value of the shipped preset the new game starts from. A preset or a sandbox page that sets another count keeps it. Answers whether it changed the option.
pub fn apply_new_game_zombies(
	host: &Host,
	count: u8,
) -> Result<bool, Exception> {
	let changed = {
		let mut options = host.options_mut();
		let Some(at) = options.sandbox.find(ZOMBIES_OPTION) else {
			return Ok(false);
		};
		let untouched = options.sandbox.value(at) == &options.sandbox.spec(at).default;
		if untouched {
			options.sandbox.set_value(at, OptionValue::Number(f64::from(count)));
		}
		untouched
	};
	if changed {
		rebuild_rule_options(host)?;
	}
	Ok(changed)
}

/// The sandbox options as the stock's sandbox variables, which the simulation's rules read (the population's, the zombies'): every option the book
/// has, with the value the game was set up with.
pub fn sandbox_variables(host: &Host) -> SandboxVariables {
	let options = host.options();
	let pairs = (0..options.sandbox.len()).map(|at| {
		let spec = options.sandbox.spec(at);
		(spec.name.clone(), value_text(spec.kind, options.sandbox.value(at)))
	});
	let mut variables = SandboxVariables::defaults();
	for pair in pairs {
		// an option the variables do not know (a mod's) or refuse keeps the variables' own value
		let _ = variables.apply_overrides(&[pair]);
	}
	variables
}

/// The text of an option's value as the sandbox variables spell it: a whole number without a fraction.
fn value_text(
	kind: OptionKind,
	value: &OptionValue,
) -> String {
	match (kind, value) {
		(_, OptionValue::Flag(flag)) => flag.to_string(),
		(_, OptionValue::Text(text)) => text.clone(),
		(OptionKind::Decimal, OptionValue::Number(number)) => number.to_string(),
		(_, OptionValue::Number(number)) => (*number as i64).to_string(),
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_choice_is_written_as_a_whole_number_and_a_decimal_keeps_its_fraction() {
		assert_eq!(value_text(OptionKind::Choice, &OptionValue::Number(6.0)), "6");
		assert_eq!(value_text(OptionKind::Decimal, &OptionValue::Number(0.65)), "0.65");
		assert_eq!(value_text(OptionKind::Boolean, &OptionValue::Flag(true)), "true");
		assert_eq!(value_text(OptionKind::Text, &OptionValue::Text("a,b".into())), "a,b");
	}
}
