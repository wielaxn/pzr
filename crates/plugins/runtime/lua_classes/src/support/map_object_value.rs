//! The Lua object of an object the map's square holds, made when something outside a Lua call (an attack's event, a menu fact) names it.

use pz_lua::{Lua, LuaError, Return, Value};
use pz_world::{ObjectKind, SquarePos};

use crate::support::host::Host;
use crate::support::target::{Square, Target};

/// The Lua object of the map's object at this place of the square's list: the same object a script reads from the square, made now when it is seen for the first time
/// (without the containers its sprite makes).
pub fn map_object_value(
	lua: &Lua,
	host: &Host,
	square: SquarePos,
	index: usize,
	kind: ObjectKind,
) -> Result<Value, LuaError> {
	let terrain = host.terrain().ok_or_else(|| LuaError::host("there is no map"))?;
	let name = {
		let world = terrain.read();
		let object = world
			.square(square)
			.and_then(|found| found.object(index))
			.ok_or_else(|| LuaError::host("no such object"))?;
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
		Return::Object {
			bits,
			class,
		} => lua.make_object(bits, &class),
		_ => Err(LuaError::host("not an object")),
	}
}
