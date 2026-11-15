//! The globals `screenToIsoX` and `screenToIsoY`: the square under a point of the window (spec/ui/scaling.md S16).

use pz_lua::{Exception, Return};
use pz_ui::logic::draw::player_viewport::player_rectangle;

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::params::{FLOAT, INT};
use crate::support::screen_to_iso::{followed_offsets, screen_to_iso};

/// The number of the first local player, the only one whose camera follows a character here.
const FIRST_LOCAL_PLAYER: i64 = 0;
/// The world zoom the answer assumes: the shipped default.
const NEUTRAL_ZOOM: f32 = 1.0;

/// Adds `screenToIsoX` and `screenToIsoY` to the global functions.
pub fn screen_to_iso_functions(b: ClassBuilder) -> ClassBuilder {
	b.static_fn("screenToIsoX", &[INT, FLOAT, FLOAT, FLOAT], "float", |c| answer(c, Axis::X))
		.static_fn("screenToIsoY", &[INT, FLOAT, FLOAT, FLOAT], "float", |c| answer(c, Axis::Y))
}

#[derive(Clone, Copy)]
enum Axis {
	X,
	Y,
}

/// S16 with the camera of the played character: it follows the character with no pan, at zoom 1.
// pzr:dev D484 the camera offsets and the world zoom are those of a camera that follows the player's character with no pan at zoom 1; the live camera's own offsets are not yet shared with the Lua host
fn answer(
	c: &Ctx<'_, '_>,
	axis: Axis,
) -> Result<Return, Exception> {
	let client = c.host.client();
	let Some(player) = client.local_player.get().filter(|_| c.int(0) == FIRST_LOCAL_PLAYER) else {
		return Ok(Return::Null);
	};
	let [x, y, z] = c.host.position(crate::support::target::Target::Player(player));
	let rectangle = player_rectangle(0, client.input.active_players.get(), client.screen.get());
	let picture = (rectangle.width as f32 * NEUTRAL_ZOOM, rectangle.height as f32 * NEUTRAL_ZOOM);
	let offsets = followed_offsets((x as f32, y as f32, z as f32), picture);
	let origin = (rectangle.x as f32, rectangle.y as f32);
	let point = (c.float32(1), c.float32(2));
	let (square_x, square_y) = screen_to_iso(point, origin, NEUTRAL_ZOOM, offsets, c.float32(3));
	Ok(Return::Float(match axis {
		Axis::X => square_x,
		Axis::Y => square_y,
	}))
}
