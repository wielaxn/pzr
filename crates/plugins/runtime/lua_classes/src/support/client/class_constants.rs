//! The constants a class table holds (`CharacterTrait.COOK`), found by the identifier they stand for.
//!
//! A definition names its trait or profession by identifier (`base:cook`); the Lua compares what `getType` answers with the constants of
//! the class tables, so the answer has to be the very object the table holds.

use pz_lua::{Lua, Value};

/// The separator between the module and the name of an identifier.
const MODULE_SEPARATOR: char = ':';
/// The separator inside a constant's name (`BURGER_FLIPPER`) that an identifier (`base:burgerflipper`) does not have.
const WORD_SEPARATOR: char = '_';

/// The name part of an identifier: `cook` of `base:cook`.
pub fn local_name(type_id: &str) -> &str {
	type_id.rsplit(MODULE_SEPARATOR).next().unwrap_or(type_id)
}

/// The identifier spelling of a constant's member name: `BURGER_FLIPPER` is `burgerflipper`.
pub fn identifier_spelling(member: &str) -> String {
	member.chars().filter(|c| *c != WORD_SEPARATOR).collect::<String>().to_ascii_lowercase()
}

/// The constant of the global class table `table_name` that stands for `type_id`, when the table has one: the constant whose member name spells the
/// identifier (`COOK` for `base:cook`), else the one that prints as the identifier (`TARGET_SHOOTER` prints `base:target_shooter`, `OUT_OF_SHAPE` prints
/// `base:out of shape`, and `SCOUT` prints `base:formerscout`).
pub fn constant_of(
	lua: &Lua,
	table_name: &str,
	type_id: &str,
) -> Option<Value> {
	let Ok(Value::Table(table)) = lua.globals().get_str(table_name) else {
		return None;
	};
	let Ok(Value::Function(pairs)) = lua.globals().get_str("pairs") else {
		return None;
	};
	let walk = pairs.call(&[Value::Table(table.clone())]).ok()?;
	let (Some(Value::Function(step)), Some(state)) = (walk.first().cloned(), walk.get(1).cloned())
	else {
		return None;
	};
	let wanted = local_name(type_id);
	let mut printing_as_wanted = None;
	let mut key = Value::Nil;
	loop {
		let next = step.call(&[state.clone(), key]).ok()?;
		let found_key = next.first().cloned().unwrap_or(Value::Nil);
		if found_key.is_nil() {
			return printing_as_wanted;
		}
		let value = next.get(1).cloned().unwrap_or(Value::Nil);
		if matches!(value, Value::Object(_)) {
			if found_key.as_text().is_some_and(|name| identifier_spelling(&name) == wanted) {
				return Some(value);
			}
			if printing_as_wanted.is_none()
				&& identifier_of(lua, &value).as_deref() == Some(type_id)
			{
				printing_as_wanted = Some(value);
			}
		}
		key = found_key;
	}
}

/// The identifier a constant of a class table stands for: the text it prints as when that is an identifier, else its member name's
/// spelling (a constant of the simulation's own enums prints as its member name).
pub fn identifier_of(
	lua: &Lua,
	constant: &Value,
) -> Option<String> {
	let Ok(Value::Function(tostring)) = lua.globals().get_str("tostring") else {
		return None;
	};
	let text = tostring.call(std::slice::from_ref(constant)).ok()?.into_iter().next()?.as_text()?;
	Some(text)
}

/// The text an object of a class prints as (a constant prints as the identifier it stands for).
pub fn text_of_object(
	lua: &Lua,
	bits: pz_lua::HandleBits,
	class_name: &str,
) -> Option<String> {
	let object = lua.make_object(bits, class_name).ok()?;
	identifier_of(lua, &object)
}
