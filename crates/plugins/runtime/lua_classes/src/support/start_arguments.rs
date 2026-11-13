//! The objects the start events hand to their listeners (spec/sim/live-start.md LS12): the cell `OnPostMapLoad` gets, as Lua values.

use pz_lua::{Lua, LuaError, Value};

use super::host::Host;
use super::target::{Square, Target};

/// The class of the cell object.
const CELL_CLASS: &str = "IsoCell";

/// The world's cell as a Lua value.
pub fn cell_value(
	host: &Host,
	lua: &Lua,
) -> Result<Value, LuaError> {
	lua.make_object(host.bits_of(Target::Cell), CELL_CLASS)
}

/// The class of a character object.
const CHARACTER_CLASS: &str = "IsoPlayer";
/// The class of a square object.
const SQUARE_CLASS: &str = "IsoGridSquare";

/// A character as a Lua value.
pub fn character_value(
	host: &Host,
	lua: &Lua,
	character: pz_entities::hecs::Entity,
) -> Result<Value, LuaError> {
	lua.make_object(host.bits_of(Target::Player(character)), CHARACTER_CLASS)
}

/// The square at these coordinates as a Lua value.
pub fn square_value(
	host: &Host,
	lua: &Lua,
	x: i32,
	y: i32,
	z: i32,
) -> Result<Value, LuaError> {
	let square = Square {
		x,
		y,
		z,
	};
	lua.make_object(host.bits_of(Target::Square(square)), SQUARE_CLASS)
}
