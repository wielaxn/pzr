//! `facts.door(door, player)`: what a door is to the played character (spec: sim/world-interaction.md WI44).

use std::rc::Rc;

use pz_lua::{Lua, LuaError, Value};
use pz_world::{DoorLock, NO_KEY_NUMBER, SquarePos};

use super::player_facts::{map_object_of, player_number, player_square, player_target, stands_in_room_of};
use crate::support::door_calls::{DoorPlace, key_numbers_of, read_door};
use crate::support::host::Host;

fn host_error(error: pz_lua::Exception) -> LuaError {
	LuaError::host(error.0)
}

/// The square across the edge a door is on.
fn square_across(
	site: &pz_world::DoorSite,
) -> SquarePos {
	if site.north {
		SquarePos::new(site.square.x, site.square.y - 1, site.square.z)
	} else {
		SquarePos::new(site.square.x - 1, site.square.y, site.square.z)
	}
}

/// The table of facts of the door: `open`, `locked`, `lockedByKey`, `keyId` (-1 for none), `hoppable`, `barricaded`, `forceLocked`, `hasKey`,
/// `playerInRoom` (the player stands in the room of either side) and `canAddCurtain`; nil when the object is not a door of the map.
pub fn door(
	lua: &Lua,
	host: &Rc<Host>,
	args: &[Value],
) -> Result<Vec<Value>, LuaError> {
	let Some((_, place)) = map_object_of(host, args.first()).filter(|(_, place)| place.kind == pz_world::ObjectKind::Door) else {
		return Ok(vec![Value::Nil]);
	};
	let at = DoorPlace {
		square: crate::support::map_squares::position_of(place.square),
		index: place.index,
	};
	let found = read_door(host, at).map_err(host_error)?;
	let player = player_target(host, player_number(args.get(1)));
	let in_room = match (player, host.terrain()) {
		(Some(player), Some(terrain)) => {
			let world = terrain.read();
			stands_in_room_of(&*world, player_square(host, player), &[found.site.square, square_across(&found.site)])
		}
		_ => false,
	};
	let facts = lua.create_table();
	facts.set_str("open", &Value::Bool(found.state.open))?;
	facts.set_str("locked", &Value::Bool(found.state.lock != DoorLock::Unlocked))?;
	facts.set_str("lockedByKey", &Value::Bool(found.state.lock == DoorLock::LockedByKey))?;
	let key = if found.state.key_number == NO_KEY_NUMBER { -1 } else { found.state.key_number };
	facts.set_str("keyId", &Value::Number(f64::from(key)))?;
	facts.set_str("hoppable", &Value::Bool(found.sprite.hoppable))?;
	facts.set_str("barricaded", &Value::Bool(found.state.barricade.is_some()))?;
	facts.set_str("forceLocked", &Value::Bool(found.sprite.force_locked))?;
	let has_key = player.is_some_and(|player| key_numbers_of(host, player).contains(&found.state.key_number)) && found.state.key_number != NO_KEY_NUMBER;
	facts.set_str("hasKey", &Value::Bool(has_key))?;
	facts.set_str("playerInRoom", &Value::Bool(in_room))?;
	// pzr:dev D651 a door can take a curtain when it is not hoppable, a garage door or a double door: the stock's rule for which doors take a sheet is unmeasured
	let can_add = !found.sprite.hoppable && !found.sprite.garage && found.sprite.double_leaf.is_none();
	facts.set_str("canAddCurtain", &Value::Bool(can_add))?;
	Ok(vec![Value::Table(facts)])
}
