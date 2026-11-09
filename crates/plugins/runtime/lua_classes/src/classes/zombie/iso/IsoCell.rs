//! The Lua class `zombie.iso.IsoCell`.
//!
//! The stand-ins a scenario needs around the sim: the cell and its squares, the world object, the survivor
//! factory, body locations and the profession definitions.
//!
//! The cell is a stub: every square is loaded, free ground, and a rectangle of them (the host's [`CellLayout`]) is
//! a room. That is all the scenario runner asks of a square (where to put the scenario player).

use std::rc::Rc;

use pz_lua::{ClassDef, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::host::Host;
use crate::support::params::{DOUBLE, INT};
use crate::support::target::{Square, Target};

pub const LONG_NAME: &str = "zombie.iso.IsoCell";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "IsoCell", LONG_NAME)
		// Lua numbers are doubles, and the signature with doubles is tried before the one with ints.
		.method("getGridSquare", &[DOUBLE, DOUBLE, DOUBLE], "IsoGridSquare", |c| {
			square_at(
				c,
				c.float(0).floor() as i32,
				c.float(1).floor() as i32,
				c.float(2).floor() as i32,
			)
		})
		.method("getGridSquare", &[INT, INT, INT], "IsoGridSquare", |c| {
			square_at(c, c.int32(0), c.int32(1), c.int32(2))
		})
		.build()
}

fn square_at(
	c: &Ctx<'_, '_>,
	x: i32,
	y: i32,
	z: i32,
) -> Result<Return, pz_lua::Exception> {
	let world = c.host.world()?;
	Ok(c.host.object(
		&world,
		Target::Square(Square {
			x,
			y,
			z,
		}),
	))
}
