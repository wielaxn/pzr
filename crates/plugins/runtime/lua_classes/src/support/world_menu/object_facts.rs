//! `facts.flag(object, name)`: whether the picture an object of the map shows has a property (a flag has an empty text).

use pz_lua::{Lua, LuaError, Value};

use super::player_facts::map_object_of;
use crate::support::host::Host;
use crate::support::map_squares::shown_sprite_name;

pub fn flag(
	_lua: &Lua,
	host: &Host,
	args: &[Value],
) -> Result<Vec<Value>, LuaError> {
	let name = args.get(1).and_then(Value::as_text).unwrap_or_default();
	let Some((_, place)) = map_object_of(host, args.first()) else {
		return Ok(vec![Value::Bool(false)]);
	};
	let Some(picture) = shown_sprite_name(host, place.square, place.index) else {
		return Ok(vec![Value::Bool(false)]);
	};
	let mut sprites = host.client().sprites.borrow_mut();
	let number = sprites.number_of(&picture);
	let has = sprites.get(number).is_some_and(|sprite| sprite.properties.contains_key(&name));
	Ok(vec![Value::Bool(has)])
}
