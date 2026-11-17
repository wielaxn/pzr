//! The globals `screenToIsoX` and `screenToIsoY`: the square under a point of the window (spec/ui/scaling.md S16); `getCameraOffX` and `getCameraOffY`:
//! the offsets of the camera's picture (render/projection.md C1).

use pz_lua::{Exception, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::params::{FLOAT, INT};
use crate::support::world_view::{FIRST_LOCAL_PLAYER, WorldView};

/// Adds `screenToIsoX`, `screenToIsoY`, `getCameraOffX` and `getCameraOffY` to the global functions.
pub fn screen_to_iso_functions(b: ClassBuilder) -> ClassBuilder {
	b.static_fn("screenToIsoX", &[INT, FLOAT, FLOAT, FLOAT], "float", |c| answer(c, Axis::X))
		.static_fn("screenToIsoY", &[INT, FLOAT, FLOAT, FLOAT], "float", |c| answer(c, Axis::Y))
		.static_fn("getCameraOffX", &[], "float", |c| Ok(camera_offset(c, Axis::X)))
		.static_fn("getCameraOffY", &[], "float", |c| Ok(camera_offset(c, Axis::Y)))
}

/// C1: the offset of the first player's camera picture; none before a game runs.
fn camera_offset(
	c: &Ctx<'_, '_>,
	axis: Axis,
) -> Return {
	let offsets = WorldView::of_player(c.host, FIRST_LOCAL_PLAYER).map_or((0.0, 0.0), |view| view.offsets);
	Return::Float(match axis {
		Axis::X => offsets.0,
		Axis::Y => offsets.1,
	})
}

#[derive(Clone, Copy)]
enum Axis {
	X,
	Y,
}

/// S16 with the camera of the played character.
fn answer(
	c: &Ctx<'_, '_>,
	axis: Axis,
) -> Result<Return, Exception> {
	let Some(view) = WorldView::of_player(c.host, c.int(0)) else {
		return Ok(Return::Null);
	};
	let (square_x, square_y) = view.ground_under((c.float32(1), c.float32(2)), c.float32(3));
	Ok(Return::Float(match axis {
		Axis::X => square_x,
		Axis::Y => square_y,
	}))
}
