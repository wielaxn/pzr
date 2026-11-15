//! What a square is made of by its tiles' flags (`has(flag)`) and whether a character can stand on it (`canStand`). The shipped helper that finds a free square
//! beside an object asks both of every square it looks at (spec: sim/timed-actions.md TA26).

use pz_lua::{Exception, ParamType, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::client::class_constants::identifier_of;
use crate::support::host::fail;
use crate::support::map_squares::{body_of, position_of};
use crate::support::target::{Square, Target};

/// Adds the flag and standing questions to `IsoGridSquare`.
pub fn square_flag_members(b: ClassBuilder) -> ClassBuilder {
	// pzr:dev D566 a square has a flag when one of its objects' tiles carries it by that name, and a character can stand on a square the map has with a solid floor and nothing solid on it; the original's tests are not specified (spec/QUESTIONS.md sim.world.square.flags.001)
	b.method("has", &[ParamType::Object], "boolean", |c| {
		let Some(flag) = c.value_arg(0).and_then(|value| identifier_of(c.lua(), &value)) else {
			return Ok(Return::Bool(false));
		};
		Ok(Return::Bool(has_flag(c, &flag)?))
	})
	.method("canStand", &[], "boolean", |c| {
		let Target::Square(square) = c.this()? else {
			return Err(fail("not a square"));
		};
		let Some(terrain) = c.host.terrain() else {
			return Ok(Return::Bool(true));
		};
		Ok(Return::Bool(
			body_of(&terrain, square).is_some_and(|body| body.solid_floor && !body.solid),
		))
	})
}

fn has_flag(
	c: &Ctx<'_, '_>,
	flag: &str,
) -> Result<bool, Exception> {
	let Target::Square(square) = c.this()? else {
		return Err(fail("not a square"));
	};
	Ok(square_has_flag(c, square, flag))
}

fn square_has_flag(
	c: &Ctx<'_, '_>,
	square: Square,
	flag: &str,
) -> bool {
	let Some(terrain) = c.host.terrain() else {
		return false;
	};
	let world = terrain.read();
	let Some(found) = world.square(position_of(square)) else {
		return false;
	};
	found.objects().any(|object| {
		world.tiles().sprite(object.sprite()).is_some_and(|definition| definition.has_flag(flag))
	})
}
