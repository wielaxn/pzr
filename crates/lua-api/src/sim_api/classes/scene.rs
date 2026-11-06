//! The stand-ins a scenario needs around the sim: the cell and its squares, the world object, the survivor
//! factory, body locations and the profession definitions.
//!
//! The cell is a stub: every square is loaded, free ground, and a rectangle of them (the host's [`CellLayout`]) is
//! a room. That is all the scenario runner asks of a square (where to put the scenario player).

use std::rc::Rc;

use pz_lua::{ClassDef, ParamType, Return};

use super::super::builder::{ClassBuilder, Ctx};
use super::super::host::{Host, fail};
use super::super::target::{Square, Target};

const INT: ParamType = ParamType::Int;
const DOUBLE: ParamType = ParamType::Double;

pub fn classes(host: &Rc<Host>) -> Vec<ClassDef> {
	vec![
		cell(host),
		square(host),
		world_object(host),
		survivor_factory(host),
		body_location(host),
		profession_definition(host),
		profession(host),
	]
}

fn cell(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "IsoCell", "zombie.iso.IsoCell")
		// Lua numbers are doubles, and the signature with doubles is tried before the one with ints.
		.method(
			"getGridSquare",
			&[DOUBLE, DOUBLE, DOUBLE],
			"IsoGridSquare",
			|c| {
				square_at(
					c,
					c.float(0).floor() as i32,
					c.float(1).floor() as i32,
					c.float(2).floor() as i32,
				)
			},
		)
		.method("getGridSquare", &[INT, INT, INT], "IsoGridSquare", |c| {
			square_at(c, c.int32(0), c.int32(1), c.int32(2))
		})
		.build()
}

fn square_at(c: &Ctx<'_, '_>, x: i32, y: i32, z: i32) -> Result<Return, pz_lua::Exception> {
	let world = c.host.world()?;
	Ok(c.host.object(&world, Target::Square(Square { x, y, z })))
}

fn this_square(c: &Ctx<'_, '_>) -> Result<Square, pz_lua::Exception> {
	match c.this()? {
		Target::Square(square) => Ok(square),
		_ => Err(fail("not a square")),
	}
}

fn square(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "IsoGridSquare", "zombie.iso.IsoGridSquare")
		.method("getX", &[], "int", |c| {
			Ok(Return::Int(i64::from(this_square(c)?.x)))
		})
		.method("getY", &[], "int", |c| {
			Ok(Return::Int(i64::from(this_square(c)?.y)))
		})
		.method("getZ", &[], "int", |c| {
			Ok(Return::Int(i64::from(this_square(c)?.z)))
		})
		.method("isFree", &[ParamType::Boolean], "boolean", |c| {
			this_square(c)?;
			Ok(Return::Bool(true))
		})
		.method("isInARoom", &[], "boolean", |c| {
			let square = this_square(c)?;
			Ok(Return::Bool(c.host.cell().is_in_room(square.x, square.y)))
		})
		.method("isOutside", &[], "boolean", |c| {
			let square = this_square(c)?;
			Ok(Return::Bool(!c.host.cell().is_in_room(square.x, square.y)))
		})
		.build()
}

fn world_object(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "IsoWorld", "zombie.iso.IsoWorld")
		.method("getCell", &[], "IsoCell", |c| {
			let world = c.host.world()?;
			Ok(c.host.object(&world, Target::Cell))
		})
		.build()
}

fn survivor_factory(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "SurvivorFactory", "zombie.characters.SurvivorFactory")
		.static_fn("CreateSurvivor", &[], "SurvivorDesc", |c| {
			let world = c.host.world()?;
			Ok(c.host.object(&world, Target::SurvivorDescription))
		})
		.build()
}

fn body_location(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(
		host,
		"ItemBodyLocation",
		"zombie.scripting.objects.ItemBodyLocation",
	)
	.describe(|host, target| match target {
		Target::Location(at) => host.location_name(at),
		_ => String::new(),
	})
	.build()
}

fn profession_definition(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(
		host,
		"CharacterProfessionDefinition",
		"zombie.characters.professions.CharacterProfessionDefinition",
	)
	.static_fn("getProfessions", &[], "ArrayList", |c| {
		let world = c.host.world()?;
		Ok(c.host.object(&world, Target::ProfessionList))
	})
	.method("getType", &[], "CharacterProfession", |c| {
		match c.this()? {
			Target::Profession(at) => {
				let world = c.host.world()?;
				Ok(c.host.object(&world, Target::ProfessionType(at)))
			}
			_ => Err(fail("not a profession definition")),
		}
	})
	.build()
}

fn profession(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(
		host,
		"CharacterProfession",
		"zombie.scripting.objects.CharacterProfession",
	)
	.describe(|host, target| match target {
		Target::ProfessionType(at) => host.professions()[at as usize].id.clone(),
		_ => String::new(),
	})
	.build()
}
