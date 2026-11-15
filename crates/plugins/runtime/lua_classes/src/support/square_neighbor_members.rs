//! The squares round a square: `getAdjacentSquare(direction)` and the eight named neighbours. The shipped helpers that find a free square to stand on
//! beside an object walk these (spec: sim/timed-actions.md TA26).

use pz_lua::{Exception, ParamType, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::client::class_constants::identifier_of;
use crate::support::host::fail;
use crate::support::map_squares::square_exists;
use crate::support::target::{Square, Target};

/// The names of the eight compass directions with the step each takes, east and south growing.
const NEIGHBOURS: [(&str, [&str; 2], (i32, i32)); 8] = [
	("N", ["getN", "N"], (0, -1)),
	("NE", ["getNE", "NE"], (1, -1)),
	("E", ["getE", "E"], (1, 0)),
	("SE", ["getSE", "SE"], (1, 1)),
	("S", ["getS", "S"], (0, 1)),
	("SW", ["getSW", "SW"], (-1, 1)),
	("W", ["getW", "W"], (-1, 0)),
	("NW", ["getNW", "NW"], (-1, -1)),
];

/// Adds the neighbour questions to `IsoGridSquare`.
pub fn square_neighbor_members(b: ClassBuilder) -> ClassBuilder {
	let b = NEIGHBOURS.iter().fold(b, |b, (_, [getter, _], step)| {
		let step = *step;
		b.method(getter, &[], "IsoGridSquare", move |c| neighbour(c, step))
	});
	b.method("getAdjacentSquare", &[ParamType::Object], "IsoGridSquare", |c| {
		let direction = c.value_arg(0).ok_or_else(|| fail("the direction is missing"))?;
		let name =
			identifier_of(c.lua(), &direction).ok_or_else(|| fail("the direction has no name"))?;
		match NEIGHBOURS.iter().find(|(known, _, _)| *known == name) {
			Some((_, _, step)) => neighbour(c, *step),
			None => Ok(Return::Null),
		}
	})
}

/// The square `step` away from this one; nothing when the map has none there.
fn neighbour(
	c: &Ctx<'_, '_>,
	step: (i32, i32),
) -> Result<Return, Exception> {
	let Target::Square(square) = c.this()? else {
		return Err(fail("not a square"));
	};
	let next = Square {
		x: square.x + step.0,
		y: square.y + step.1,
		z: square.z,
	};
	if !square_exists(c.host, next) {
		return Ok(Return::Null);
	}
	let world = c.host.world()?;
	Ok(c.host.object(&world, Target::Square(next)))
}
