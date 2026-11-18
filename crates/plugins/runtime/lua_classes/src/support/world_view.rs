//! What the played character's camera shows of the world: where a point of the map is on the screen and which map point lies under a screen point
//! (spec/ui/scaling.md S16; render/projection.md W1, C1; render/camera.md K10). The camera is the one the window runs for the game; a host with no window
//! shows a camera that follows the character with no pan at the neutral zoom.

use pz_ui::logic::draw::player_viewport::player_rectangle;

use crate::support::client::ClientState;
use crate::support::host::Host;
use crate::support::screen_to_iso::{followed_offsets, screen_to_iso};
use crate::support::target::Target;

/// The number of the first local player, the only one whose camera follows a character here.
pub const FIRST_LOCAL_PLAYER: i64 = 0;
/// The world zoom a host with no window camera answers: the shipped default.
pub const NEUTRAL_ZOOM: f32 = 1.0;
/// Render W1: one square east and one south move the picture this many units across.
const HALF_TILE_WIDTH_UNITS: f32 = 64.0;
/// Render W1: one square east and one south move the picture this many units down.
const HALF_TILE_HEIGHT_UNITS: f32 = 32.0;
/// Render W1: one level lifts a point by this many units.
const LEVEL_HEIGHT_UNITS: f32 = 192.0;

/// The zoom the played game's camera shows now, the one `getZoom` reports (Z9).
pub fn live_zoom(client: &ClientState) -> f32 {
	client.camera.get().map_or(NEUTRAL_ZOOM, |camera| camera.zoom)
}

/// The camera of one player: the corner of its rectangle on the screen, the zoom and the offsets of the picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldView {
	pub origin: (f32, f32),
	pub zoom: f32,
	pub offsets: (f32, f32),
	/// The pan the aim and the pan key put on the offsets.
	pub pan: (f32, f32),
	/// The floor the camera follows.
	pub level: f32,
}

impl WorldView {
	/// The view of the played character; `None` when player `index` is not the first local player or no game runs.
	// pzr:dev D484 a host that no window runs shares no camera: the offsets and the zoom are then those of a camera that follows the character with no pan at zoom 1
	pub fn of_player(
		host: &Host,
		index: i64,
	) -> Option<WorldView> {
		let client = host.client();
		let player = client.local_player.get().filter(|_| index == FIRST_LOCAL_PLAYER)?;
		let [x, y, z] = host.position(Target::Player(player));
		let rectangle = player_rectangle(0, client.input.active_players.get(), client.screen.get());
		let origin = (rectangle.x as f32, rectangle.y as f32);
		if let Some(camera) = client.camera.get() {
			return Some(WorldView {
				origin,
				zoom: camera.zoom,
				offsets: (camera.offsets.0 as f32, camera.offsets.1 as f32),
				pan: (camera.pan.0 as f32, camera.pan.1 as f32),
				level: z as f32,
			});
		}
		let picture = (rectangle.width as f32 * NEUTRAL_ZOOM, rectangle.height as f32 * NEUTRAL_ZOOM);
		Some(WorldView {
			origin,
			zoom: NEUTRAL_ZOOM,
			offsets: followed_offsets((x as f32, y as f32, z as f32), picture),
			pan: (0.0, 0.0),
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

	/// The point of the picture, in world units, the screen point shows: the zoomed point cut to whole units plus the offsets, as S16 takes it.
	pub fn units_under(
		&self,
		point: (f32, f32),
	) -> (f32, f32) {
		(((point.0 - self.origin.0) * self.zoom).trunc() + self.offsets.0, ((point.1 - self.origin.1) * self.zoom).trunc() + self.offsets.1)
	}

	/// The picture's place, in world units, of the corner of the tile at `(x, y)` on floor `z` (render W1).
	pub fn units_of(
		x: f32,
		y: f32,
		z: f32,
	) -> (f32, f32) {
		(HALF_TILE_WIDTH_UNITS * (x - y), HALF_TILE_HEIGHT_UNITS * (x + y) - LEVEL_HEIGHT_UNITS * z)
	}

	/// The screen point of the map point `(x, y)` at height `z` (in levels).
	pub fn screen_of(
		&self,
		x: f32,
		y: f32,
		z: f32,
	) -> (f32, f32) {
		let (across, down) = WorldView::units_of(x, y, z);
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
			pan: (0.0, 0.0),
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

	// K10: a pixel is `zoom` units wide, so the screen point of a map point and the ground under it agree at every zoom, with a pan in the offsets.
	#[test]
	fn the_screen_point_and_the_ground_under_it_agree_at_every_zoom_and_pan() {
		for zoom in [0.25_f32, 0.5, 0.75, 1.0, 1.25, 1.5, 2.0, 2.5] {
			let picture = (1280.0 * zoom, 720.0 * zoom);
			let followed = followed_offsets((100.5, 200.5, 0.0), picture);
			let offsets = (followed.0 + 96.0, followed.1 - 64.0);
			let view = WorldView {
				origin: (0.0, 0.0),
				zoom,
				offsets,
				pan: (96.0, -64.0),
				level: 0.0,
			};
			let (sx, sy) = view.screen_of(100.5, 200.5, 0.0);
			let (x, y) = view.ground_under((sx, sy), 0.0);
			// a pixel covers `zoom` units, so the ground under its corner is within about a unit of the exact point
			assert!((x - 100.5).abs() < 0.05 * zoom.max(1.0) && (y - 200.5).abs() < 0.05 * zoom.max(1.0), "zoom {zoom}: {x} {y}");
		}
	}

	// K10: the picture's point under a screen point is the zoomed pixel cut to whole units plus the offsets.
	#[test]
	fn the_picture_point_under_a_screen_point_is_the_zoomed_point_plus_the_offsets() {
		let view = WorldView {
			origin: (10.0, 20.0),
			zoom: 2.0,
			offsets: (100.0, -50.0),
			pan: (0.0, 0.0),
			level: 0.0,
		};
		assert_eq!(view.units_under((110.0, 70.0)), (300.0, 50.0));
	}
}
