//! What the played character's camera shows of the world: where a point of the map is on the screen and which map point lies under a screen point
//! (spec/ui/scaling.md S16; render/projection.md W1, C1). The camera follows the character with no pan at the neutral zoom.

use pz_ui::logic::draw::player_viewport::player_rectangle;

use crate::support::host::Host;
use crate::support::screen_to_iso::{followed_offsets, screen_to_iso};
use crate::support::target::Target;

/// The number of the first local player, the only one whose camera follows a character here.
pub const FIRST_LOCAL_PLAYER: i64 = 0;
/// The world zoom the answers assume: the shipped default.
pub const NEUTRAL_ZOOM: f32 = 1.0;
/// Render W1: one square east and one south move the picture this many units across.
const HALF_TILE_WIDTH_UNITS: f32 = 64.0;
/// Render W1: one square east and one south move the picture this many units down.
const HALF_TILE_HEIGHT_UNITS: f32 = 32.0;
/// Render W1: one level lifts a point by this many units.
const LEVEL_HEIGHT_UNITS: f32 = 192.0;

/// The camera of one player: the corner of its rectangle on the screen, the zoom and the offsets of the picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldView {
	pub origin: (f32, f32),
	pub zoom: f32,
	pub offsets: (f32, f32),
	/// The floor the camera follows.
	pub level: f32,
}

impl WorldView {
	/// The view of the played character; `None` when player `index` is not the first local player or no game runs.
	// pzr:dev D484 the camera offsets and the world zoom are those of a camera that follows the player's character with no pan at zoom 1; the live camera's own offsets are not yet shared with the Lua host
	pub fn of_player(
		host: &Host,
		index: i64,
	) -> Option<WorldView> {
		let client = host.client();
		let player = client.local_player.get().filter(|_| index == FIRST_LOCAL_PLAYER)?;
		let [x, y, z] = host.position(Target::Player(player));
		let rectangle = player_rectangle(0, client.input.active_players.get(), client.screen.get());
		let picture = (rectangle.width as f32 * NEUTRAL_ZOOM, rectangle.height as f32 * NEUTRAL_ZOOM);
		Some(WorldView {
			origin: (rectangle.x as f32, rectangle.y as f32),
			zoom: NEUTRAL_ZOOM,
			offsets: followed_offsets((x as f32, y as f32, z as f32), picture),
			level: z as f32,
		})
	}

	/// The map point `(x, y)` on floor `level` under the screen point.
	pub fn ground_under(
		&self,
		point: (f32, f32),
		level: f32,
	) -> (f32, f32) {
		screen_to_iso(point, self.origin, self.zoom, self.offsets, level)
	}

	/// The screen point of the map point `(x, y)` at height `z` (in levels).
	pub fn screen_of(
		&self,
		x: f32,
		y: f32,
		z: f32,
	) -> (f32, f32) {
		let across = HALF_TILE_WIDTH_UNITS * (x - y);
		let down = HALF_TILE_HEIGHT_UNITS * (x + y) - LEVEL_HEIGHT_UNITS * z;
		((across - self.offsets.0) / self.zoom + self.origin.0, (down - self.offsets.1) / self.zoom + self.origin.1)
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn view() -> WorldView {
		let offsets = followed_offsets((100.5, 200.5, 0.0), (1280.0, 720.0));
		WorldView {
			origin: (0.0, 0.0),
			zoom: 1.0,
			offsets,
			level: 0.0,
		}
	}

	// W1 and S16 are inverse of one another: the ground point under the screen point of a map point is that map point (the fractions of the screen point are cut).
	#[test]
	fn the_screen_point_of_a_map_point_lies_over_that_map_point() {
		let view = view();
		let (sx, sy) = view.screen_of(103.5, 198.5, 0.0);
		let (x, y) = view.ground_under((sx, sy), 0.0);
		assert!((x - 103.5).abs() < 0.05 && (y - 198.5).abs() < 0.05, "{x} {y}");
	}

	// W1: a level lifts a point by 192 units.
	#[test]
	fn a_level_lifts_a_point_by_one_hundred_ninety_two_pixels() {
		let view = view();
		let ground = view.screen_of(100.0, 200.0, 0.0);
		let upstairs = view.screen_of(100.0, 200.0, 1.0);
		assert_eq!(ground.1 - upstairs.1, 192.0);
		assert_eq!(ground.0, upstairs.0);
	}

	// C1: the followed character stands a little below the middle of the picture.
	#[test]
	fn the_followed_character_is_drawn_near_the_middle_of_the_picture() {
		let (sx, sy) = view().screen_of(100.5, 200.5, 0.0);
		assert!((sx - 640.0).abs() < 1.0, "{sx}");
		assert!((sy - 416.0).abs() < 1.0, "{sy}");
	}
}
