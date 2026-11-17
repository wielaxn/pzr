//! `facts.window(window, player)`: what a window is to the played character (spec: sim/world-interaction.md WI45, WI46).

use std::rc::Rc;

use pz_lua::{Lua, LuaError, Table, Value};
use pz_world::{ObjectKind, SquarePos, WorldView, window_at};

use super::player_facts::{curtain_on, map_object_of, player_number, player_square, player_target, room_of, stands_in_room_of};
use crate::support::host::Host;
use crate::support::map_squares::position_of;
use crate::support::target::{Square, Target};

/// The sprite property of a window whose sprite has no `Open Window` entry.
const LOCKED_SPRITE_PROPERTY: &str = "WindowLocked";

/// The window's own square and the square across its edge.
fn window_squares(
	site: &pz_world::WindowSite,
) -> (SquarePos, SquarePos) {
	let own = site.square;
	let across = if site.north {
		SquarePos::new(own.x, own.y - 1, own.z)
	} else {
		SquarePos::new(own.x - 1, own.y, own.z)
	};
	(own, across)
}

/// The square that holds the window's curtain: the one of the window's two squares that is indoors, the window's own when both or neither are.
fn curtain_square(
	world: &dyn WorldView,
	own: SquarePos,
	across: SquarePos,
) -> SquarePos {
	if room_of(world, own).is_none() && room_of(world, across).is_some() {
		across
	} else {
		own
	}
}

/// The Lua object of the map's object at this place.
fn map_object_value(
	lua: &Lua,
	host: &Host,
	square: SquarePos,
	index: usize,
	kind: ObjectKind,
) -> Result<Value, LuaError> {
	let terrain = host.terrain().ok_or_else(|| LuaError::host("there is no map"))?;
	let name = {
		let world = terrain.read();
		let object = world.square(square).and_then(|found| found.object(index)).ok_or_else(|| LuaError::host("no such object"))?;
		world.tiles().name(object.sprite()).to_owned()
	};
	let at = Square {
		x: square.x,
		y: square.y,
		z: square.z,
	};
	let sprite = host.client().sprites.borrow_mut().number_of(&name);
	let (object, _) = host.object_book().map_object(at, index, sprite, kind);
	let world = host.world().map_err(|e| LuaError::host(e.0))?;
	match host.object(&world, Target::Object(object)) {
		pz_lua::Return::Object {
			bits,
			class,
		} => lua.make_object(bits, &class),
		_ => Err(LuaError::host("not an object")),
	}
}

fn set_bool(
	facts: &Table,
	name: &str,
	value: bool,
) -> Result<(), LuaError> {
	facts.set_str(name, &Value::Bool(value))
}

/// The table of facts of the window: its state (`open`, `smashed`, `glassRemoved`, `locked`, `permaLocked`, `barricaded`, `canClimb`, `spriteLocked`), the
/// player's place (`playerInRoom`: in the room of either side, `playerOutdoors`) and its curtain (`curtain`: the object or nil, `curtainOpen`,
/// `curtainReachable`: the curtain's entries show from this side only); nil when the object is not a window of the map.
pub fn window(
	lua: &Lua,
	host: &Rc<Host>,
	args: &[Value],
) -> Result<Vec<Value>, LuaError> {
	let Some((_, place)) = map_object_of(host, args.first()).filter(|(_, place)| place.kind == ObjectKind::Window) else {
		return Ok(vec![Value::Nil]);
	};
	let terrain = host.terrain().ok_or_else(|| LuaError::host("there is no map"))?;
	let world = terrain.read();
	let found = window_at(&*world, position_of(place.square), place.index).ok_or_else(|| LuaError::host("not a window any more"))?;
	let (own, across) = window_squares(&found.site);
	let player = player_target(host, player_number(args.get(1)));
	let player_at = player.map(|player| player_square(host, player));
	let facts = lua.create_table();
	set_bool(&facts, "open", found.state.open)?;
	set_bool(&facts, "smashed", found.state.smashed)?;
	set_bool(&facts, "glassRemoved", found.state.glass_removed)?;
	set_bool(&facts, "locked", found.state.locked)?;
	set_bool(&facts, "permaLocked", found.state.permanently_locked)?;
	set_bool(&facts, "barricaded", found.state.barricade.is_some())?;
	set_bool(&facts, "canClimb", found.state.is_passable())?;
	let sprite_name = world.tiles().name(found.sprite.id).to_owned();
	let locked_sprite = {
		let mut sprites = host.client().sprites.borrow_mut();
		let number = sprites.number_of(&sprite_name);
		sprites.get(number).is_some_and(|sprite| sprite.properties.contains_key(LOCKED_SPRITE_PROPERTY))
	};
	set_bool(&facts, "spriteLocked", locked_sprite)?;
	set_bool(&facts, "playerInRoom", player_at.is_some_and(|at| stands_in_room_of(&*world, at, &[own, across])))?;
	set_bool(&facts, "playerOutdoors", player_at.is_none_or(|at| room_of(&*world, at).is_none()))?;
	let square = curtain_square(&*world, own, across);
	if let Some((index, open)) = curtain_on(&*world, square) {
		drop(world);
		facts.set_str("curtain", &map_object_value(lua, host, square, index, ObjectKind::Curtain)?)?;
		set_bool(&facts, "curtainOpen", open)?;
		let reachable = player_at.is_some_and(|at| {
			let world = terrain.read();
			room_of(&*world, square).is_none() || room_of(&*world, at).is_some()
		});
		set_bool(&facts, "curtainReachable", reachable)?;
	}
	Ok(vec![Value::Table(facts)])
}
