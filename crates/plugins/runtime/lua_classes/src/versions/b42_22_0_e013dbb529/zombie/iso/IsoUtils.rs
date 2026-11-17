//! The Lua class `zombie.iso.IsoUtils`: distances between map points, and the screen position of a map point before the camera is taken off (spec:
//! render/projection.md W1; ui/scaling.md S16).

use std::rc::Rc;

use pz_lua::{ClassDef, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::host::Host;
use crate::support::params::{FLOAT, INT};

pub const LONG_NAME: &str = "zombie.iso.IsoUtils";

/// W1: one square east and one south move a point this many units across and down.
const HALF_TILE_WIDTH_UNITS: f32 = 64.0;
const HALF_TILE_HEIGHT_UNITS: f32 = 32.0;
/// W1: one level lifts a point by this many units.
const LEVEL_HEIGHT_UNITS: f32 = 192.0;

pub fn build(host: &Rc<Host>) -> ClassDef {
	let b = ClassBuilder::new(host, "IsoUtils", LONG_NAME);
	distances(screen_positions(b)).build()
}

/// The unit position of the map point `(x, y, z)` on the screen before the camera's offsets, across and down.
fn screen_position(c: &Ctx<'_, '_>) -> (f32, f32) {
	let (x, y, z) = (c.float32(0), c.float32(1), c.float32(2));
	(HALF_TILE_WIDTH_UNITS * (x - y), HALF_TILE_HEIGHT_UNITS * (x + y) - LEVEL_HEIGHT_UNITS * z)
}

/// `XToScreen`, `YToScreen` and their exact forms.
fn screen_positions(b: ClassBuilder) -> ClassBuilder {
	let params = [FLOAT, FLOAT, FLOAT, INT];
	b.static_fn("XToScreen", &params, "float", |c| Ok(Return::Float(screen_position(c).0)))
		.static_fn("XToScreenExact", &params, "float", |c| {
			Ok(Return::Float(screen_position(c).0))
		})
		.static_fn("YToScreen", &params, "float", |c| Ok(Return::Float(screen_position(c).1)))
		.static_fn("YToScreenExact", &params, "float", |c| {
			Ok(Return::Float(screen_position(c).1))
		})
}

/// The straight distance between two points of the map: over the ground for four numbers, in space for six.
fn straight_distance(c: &Ctx<'_, '_>) -> f32 {
	squared_distance(c).sqrt()
}

fn squared_distance(c: &Ctx<'_, '_>) -> f32 {
	let space = c.call().args.len() == 6;
	let (x1, y1, x2, y2) = if space {
		(c.float32(0), c.float32(1), c.float32(3), c.float32(4))
	} else {
		(c.float32(0), c.float32(1), c.float32(2), c.float32(3))
	};
	let height = if space {
		c.float32(2) - c.float32(5)
	} else {
		0.0
	};
	(x2 - x1).powi(2) + (y2 - y1).powi(2) + height.powi(2)
}

/// The distance in whole squares walked along the two axes.
fn manhattan_distance(c: &Ctx<'_, '_>) -> f32 {
	let space = c.call().args.len() == 6;
	let (x1, y1, x2, y2) = if space {
		(c.float32(0), c.float32(1), c.float32(3), c.float32(4))
	} else {
		(c.float32(0), c.float32(1), c.float32(2), c.float32(3))
	};
	let height = if space {
		(c.float32(2) - c.float32(5)).abs()
	} else {
		0.0
	};
	(x2 - x1).abs() + (y2 - y1).abs() + height
}

/// `DistanceTo`, `DistanceToSquared` and `DistanceManhatten`, each for four numbers (two points on the ground) and for six (in space).
fn distances(b: ClassBuilder) -> ClassBuilder {
	let ground = [FLOAT, FLOAT, FLOAT, FLOAT];
	let space = [FLOAT, FLOAT, FLOAT, FLOAT, FLOAT, FLOAT];
	[ground.as_slice(), space.as_slice()].into_iter().fold(b, |b, params| {
		b.static_fn("DistanceTo", params, "float", |c| Ok(Return::Float(straight_distance(c))))
			.static_fn("DistanceToSquared", params, "float", |c| {
				Ok(Return::Float(squared_distance(c)))
			})
			.static_fn("DistanceManhatten", params, "float", |c| {
				Ok(Return::Float(manhattan_distance(c)))
			})
	})
}
