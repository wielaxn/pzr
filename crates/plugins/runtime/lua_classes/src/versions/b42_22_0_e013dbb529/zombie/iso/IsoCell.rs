//! The Lua class `zombie.iso.IsoCell`.
//!
//! The stand-ins a scenario needs around the sim: the cell and its squares, the world object, the survivor
//! factory, body locations and the profession definitions.
//!
//! The cell is a stub: every square is loaded, free ground, and a rectangle of them (the host's [`CellLayout`]) is
//! a room. That is all the scenario runner asks of a square (where to put the scenario player). A host that was given the game's map
//! answers from the map instead: a square exists where the map has one.

use std::rc::Rc;

use pz_actors::ZombieKind;
use pz_entities::hecs::{Entity, With};
use pz_lua::{ClassDef, ParamType, Return};

use super::iso_chunk_map::chunk_map_of_player;
use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::character_events::object_value;
use crate::support::host::Host;
use crate::support::map_squares::square_exists;
use crate::support::params::{DOUBLE, INT, nothing};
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
		.method("getChunkMap", &[INT], "IsoChunkMap", |c| {
			Ok(chunk_map_of_player(c.host.client(), c.int(0)))
		})
		.method("getZombieList", &[], "ArrayList", zombie_list)
		// pzr:dev D545 no object is being dragged for placement: the cell answers nil for every player
		.method("getDrag", &[INT], "KahluaTable", |_| Ok(Return::Null))
		// pzr:dev D545 setting the drag object of a player keeps nothing: the build cursors are not drawn or kept by the cell, so `getDrag` stays nil
		.method("setDrag", &[ParamType::Object, INT], "void", |_| nothing())
		.build()
}

/// The zombies of the world, as a new list of the zombie objects: the ones the population made (live-start LS19; `Zombies` 6 makes none).
fn zombie_list(c: &Ctx<'_, '_>) -> Result<Return, pz_lua::Exception> {
	let zombies: Vec<Entity> = {
		let world = c.host.world()?;
		world.runner.world.query::<With<Entity, &ZombieKind>>().iter().collect()
	};
	let mut objects = Vec::with_capacity(zombies.len());
	for zombie in zombies {
		objects.push(object_value(c, Target::Player(zombie))?);
	}
	Ok(c.host.client().lists.make("ArrayList", objects))
}

fn square_at(
	c: &Ctx<'_, '_>,
	x: i32,
	y: i32,
	z: i32,
) -> Result<Return, pz_lua::Exception> {
	let square = Square {
		x,
		y,
		z,
	};
	// a square the map does not have (its chunk is not made, or nothing stands on that level) is nil
	if !square_exists(c.host, square) {
		return Ok(Return::Null);
	}
	let world = c.host.world()?;
	Ok(c.host.object(&world, Target::Square(square)))
}
