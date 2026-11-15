//! The Lua class `zombie.iso.IsoGridSquare`.
//!
//! The stand-ins a scenario needs around the sim: the cell and its squares, the world object, the survivor
//! factory, body locations and the profession definitions.
//!
//! The cell is a stub: every square is loaded, free ground, and a rectangle of them (the host's [`CellLayout`]) is
//! a room. That is all the scenario runner asks of a square (where to put the scenario player).

use std::rc::Rc;

use pz_lua::{ClassDef, ParamType, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::floor_members::world_objects;
use crate::support::host::{Host, fail};
use crate::support::square_members::square_members;
use crate::support::target::{Square, Target};

pub const LONG_NAME: &str = "zombie.iso.IsoGridSquare";

pub fn build(host: &Rc<Host>) -> ClassDef {
	let b = ClassBuilder::new(host, "IsoGridSquare", LONG_NAME)
		.method("getX", &[], "int", |c| Ok(Return::Int(i64::from(this_square(c)?.x))))
		.method("getY", &[], "int", |c| Ok(Return::Int(i64::from(this_square(c)?.y))))
		.method("getZ", &[], "int", |c| Ok(Return::Int(i64::from(this_square(c)?.z))))
		.method("isFree", &[ParamType::Boolean], "boolean", |c| {
			this_square(c)?;
			Ok(Return::Bool(true))
		})
		.method("isInARoom", &[], "boolean", |c| {
			let square = this_square(c)?;
			Ok(Return::Bool(c.host.cell().is_in_room(square.x, square.y)))
		})
		.method("getWorldObjects", &[], "ArrayList", |c| world_objects(c, this_square(c)?))
		.method("isOutside", &[], "boolean", |c| {
			let square = this_square(c)?;
			Ok(Return::Bool(!c.host.cell().is_in_room(square.x, square.y)))
		});
	square_members(b).build()
}

fn this_square(c: &Ctx<'_, '_>) -> Result<Square, pz_lua::Exception> {
	match c.this()? {
		Target::Square(square) => Ok(square),
		_ => Err(fail("not a square")),
	}
}
