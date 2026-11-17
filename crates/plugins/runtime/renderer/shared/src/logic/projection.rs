//! World position to screen position, the camera that follows the player, and where a tile sprite is drawn.
//! spec: render.projection.world.001, render.projection.camera.001, render.projection.zoom.001,
//! render.projection.sprite.001 (`spec/render/projection.md`).
//!
//! All "exact" numbers are in zoomed units; a screen pixel is the exact number divided by the zoom factor.

/// W1: width of a tile's floor diamond in units at zoom 1.
pub const TILE_WIDTH_UNITS: f64 = 128.0;
/// W1: height of a tile's floor diamond in units at zoom 1.
pub const TILE_HEIGHT_UNITS: f64 = 64.0;
/// W1: how far one level lifts a point on screen, in units.
pub const LEVEL_HEIGHT_UNITS: f64 = 192.0;
/// C1: how far below the window centre the player's feet sit, in units.
pub const FEET_BELOW_CENTRE_UNITS: f64 = 56.0;
/// S1: the default sprite frame is this wide, centred on the tile.
pub const FRAME_WIDTH_UNITS: f64 = 128.0;
/// S1: the default sprite frame is this tall, its bottom 64 rows being the floor diamond.
pub const FRAME_HEIGHT_UNITS: f64 = 256.0;
/// S1: the frame's top-left unit lies this far left of the tile's north corner.
pub const FRAME_ANCHOR_X_UNITS: f64 = 64.0;
/// S1: the frame's top-left unit lies this far above the tile's north corner.
pub const FRAME_ANCHOR_Y_UNITS: f64 = 192.0;

/// W1: the screen position of a world point before the camera: `(64 (x - y), 32 (x + y) - 192 z)`.
pub fn world_to_screen_units(
	x: f64,
	y: f64,
	z: f64,
) -> (f64, f64) {
	(TILE_WIDTH_UNITS / 2.0 * (x - y), TILE_HEIGHT_UNITS / 2.0 * (x + y) - LEVEL_HEIGHT_UNITS * z)
}

/// The window the camera looks through and the zoom factor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera {
	/// C1: the horizontal offset in zoomed units, a whole number.
	pub offset_x: i64,
	/// C1: the vertical offset in zoomed units, a whole number.
	pub offset_y: i64,
	pub zoom: f64,
	pub width: u32,
	pub height: u32,
}

/// The place of the player the camera follows (fractions of a tile included) and its level.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FollowedPosition {
	pub x: f64,
	pub y: f64,
	pub level: f64,
}

/// A sprite's trimmed image placed on screen, in pixels of the final picture.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PixelRect {
	pub left: f64,
	pub top: f64,
	pub width: f64,
	pub height: f64,
}

impl Camera {
	/// C1: the camera of a player at `at` in a `width` by `height` window, offsets truncated toward zero.
	pub fn following(
		at: FollowedPosition,
		zoom: f64,
		width: u32,
		height: u32,
	) -> Camera {
		let (wx, wy) = world_to_screen_units(at.x, at.y, at.level);
		let half_window_x = f64::from(width) * zoom / 2.0;
		let half_window_y = f64::from(height) * zoom / 2.0;
		Camera {
			offset_x: (wx - half_window_x).trunc() as i64,
			offset_y: (wy - half_window_y - FEET_BELOW_CENTRE_UNITS).trunc() as i64,
			zoom,
			width,
			height,
		}
	}

	/// C1: what the whole-pixel cut of [`Camera::following`] leaves out of each offset, in zoomed units: the place the exact camera is right of the
	/// cut one (left of it when negative), less than a whole unit.
	pub fn following_remainder(
		at: FollowedPosition,
		zoom: f64,
		width: u32,
		height: u32,
	) -> (f64, f64) {
		let (wx, wy) = world_to_screen_units(at.x, at.y, at.level);
		let exact_x = wx - f64::from(width) * zoom / 2.0;
		let exact_y = wy - f64::from(height) * zoom / 2.0 - FEET_BELOW_CENTRE_UNITS;
		(exact_x - exact_x.trunc(), exact_y - exact_y.trunc())
	}

	/// The world picture: what the world pass draws before it is scaled to the window (final-pass.md S2). It is the
	/// camera at zoom 1 for a window `zoom` times as large, with the same offsets (C1 counts them in zoomed units
	/// already), so every sprite sits on whole pixels at any zoom.
	pub fn world_picture(&self) -> Camera {
		Camera {
			zoom: 1.0,
			width: (f64::from(self.width) * self.zoom).round() as u32,
			height: (f64::from(self.height) * self.zoom).round() as u32,
			..*self
		}
	}

	/// C2: the exact screen position of a world point.
	pub fn exact_position(
		&self,
		x: f64,
		y: f64,
		z: f64,
	) -> (f64, f64) {
		let (wx, wy) = world_to_screen_units(x, y, z);
		(wx - self.offset_x as f64, wy - self.offset_y as f64)
	}

	/// C2: the pixel of an exact position.
	pub fn exact_to_pixels(
		&self,
		exact: (f64, f64),
	) -> (f64, f64) {
		(exact.0 / self.zoom, exact.1 / self.zoom)
	}

	/// S1, S2: the pixels a trimmed sprite image covers, for the tile whose north corner is at `corner` (an exact
	/// position). `frame` is the size of the image's untrimmed frame, `offset` the image's offset inside it, `size` its
	/// own pixel size.
	pub fn sprite_rect(
		&self,
		corner: (f64, f64),
		frame: (f64, f64),
		offset: (f64, f64),
		size: (f64, f64),
	) -> PixelRect {
		let (frame_left, frame_top) = frame_origin(frame);
		PixelRect {
			left: (corner.0 + frame_left + offset.0) / self.zoom,
			top: (corner.1 + frame_top + offset.1) / self.zoom,
			width: size.0 / self.zoom,
			height: size.1 / self.zoom,
		}
	}
}

/// S2: the frame that places a sprite. A tree's own frame is its place (below); every other sprite is placed as if its frame were the
/// default 128 by 256, whatever its size: the scene's plain objects with a jumbo tree's picture and the large blood pools measure that
/// way (`r_sprites`: the jumbo pictures as plain objects keep the S1 anchor).
pub fn anchor_frame(
	frame: (f64, f64),
	is_tree: bool,
) -> (f64, f64) {
	if is_tree {
		frame
	} else {
		(FRAME_WIDTH_UNITS, FRAME_HEIGHT_UNITS)
	}
}

/// S2: where a sprite's untrimmed frame has its top-left unit, from the tile's north corner. A tree's frame is centred on the tile and
/// its bottom edge lies on the tile's south corner, whatever its size: the default 128 by 256 frame gives S1's (-64, -192), and
/// the 896 by 1024 frame of the biggest jumbo trees puts the trunk's foot on the tile. Source: oracle (`r_spawn_foliage`, the
/// stump `e_redmapleJUMBOXXL_1_14` at its tile: frame at (-448, -960) from the corner, mean colour difference 11.6 of 255) and
/// `r_spawn_foliage_far`, the whole tree centred over its trunk.
fn frame_origin(frame: (f64, f64)) -> (f64, f64) {
	(-frame.0 / 2.0, TILE_HEIGHT_UNITS - frame.1)
}

/// A step on the screen (right, down, in units) as the step of the world's x and y that makes it. The inverse of the
/// ground projection `screen = (64 (x - y), 32 (x + y))` of spec `render.projection.world.001`.
pub fn screen_units_to_world(
	right_units: f64,
	down_units: f64,
) -> (f64, f64) {
	let across = right_units / TILE_WIDTH_UNITS;
	let down = down_units / TILE_HEIGHT_UNITS;
	(across + down, down - across)
}

#[cfg(test)]
mod tests {
	use super::*;

	/// Numbers read from a stock sidecar: player at 10690.5, 9377.5 on level 0, window 1280 by 720, zoom 1.
	#[test]
	fn camera_offsets_match_a_stock_shot() {
		let at = FollowedPosition {
			x: 10690.5,
			y: 9377.5,
			level: 0.0,
		};
		let camera = Camera::following(at, 1.0, 1280, 720);
		assert_eq!((camera.offset_x, camera.offset_y), (83392, 641760));
	}

	#[test]
	fn the_world_picture_is_the_zoom_one_window_the_zoomed_window_covers_with_the_same_offsets() {
		let at = FollowedPosition {
			x: 10690.5,
			y: 9377.5,
			level: 0.0,
		};
		let zoomed = Camera::following(at, 2.0, 1280, 720);
		let world = zoomed.world_picture();
		assert_eq!((world.width, world.height, world.zoom), (2560, 1440, 1.0));
		assert_eq!((world.offset_x, world.offset_y), (zoomed.offset_x, zoomed.offset_y));
		assert_eq!(world, Camera::following(at, 1.0, 2560, 1440));
	}

	#[test]
	fn camera_offsets_on_level_one_match_a_stock_shot() {
		let at = FollowedPosition {
			x: 10628.5,
			y: 9385.5,
			level: 1.0,
		};
		let camera = Camera::following(at, 1.0, 1280, 720);
		assert_eq!((camera.offset_x, camera.offset_y), (78912, 639840));
	}

	#[test]
	fn a_north_corner_lands_where_the_stock_client_put_it() {
		let camera = Camera::following(
			FollowedPosition {
				x: 10690.5,
				y: 9377.5,
				level: 0.0,
			},
			1.0,
			1280,
			720,
		);
		assert_eq!(camera.exact_position(10686.0, 9373.0, 0.0), (640.0, 128.0));
		assert_eq!(camera.exact_position(10686.0, 9374.0, 0.0), (576.0, 160.0));
	}

	#[test]
	fn one_level_lifts_a_point_by_192_units() {
		let camera = Camera::following(
			FollowedPosition {
				x: 10.0,
				y: 10.0,
				level: 0.0,
			},
			1.0,
			1280,
			720,
		);
		let ground = camera.exact_position(12.0, 11.0, 0.0);
		let upstairs = camera.exact_position(12.0, 11.0, 1.0);
		assert_eq!(ground.1 - upstairs.1, 192.0);
	}

	#[test]
	fn zoom_divides_exact_numbers_into_pixels() {
		let camera = Camera::following(
			FollowedPosition {
				x: 100.5,
				y: 100.5,
				level: 0.0,
			},
			2.0,
			1280,
			720,
		);
		let pixels = camera.exact_to_pixels((640.0, 384.0));
		assert_eq!(pixels, (320.0, 192.0));
	}

	#[test]
	fn a_trimmed_sprite_sits_at_the_corner_minus_the_frame_anchor_plus_its_offsets() {
		let camera = Camera {
			offset_x: 0,
			offset_y: 0,
			zoom: 1.0,
			width: 1280,
			height: 720,
		};
		let rect = camera.sprite_rect((640.0, 384.0), (128.0, 256.0), (10.0, 20.0), (100.0, 200.0));
		assert_eq!((rect.left, rect.top, rect.width, rect.height), (586.0, 212.0, 100.0, 200.0));
	}

	#[test]
	fn only_a_tree_keeps_its_own_frame_for_its_place() {
		assert_eq!(anchor_frame((896.0, 1024.0), true), (896.0, 1024.0));
		assert_eq!(anchor_frame((896.0, 1024.0), false), (128.0, 256.0));
		assert_eq!(anchor_frame((128.0, 256.0), false), (128.0, 256.0));
	}

	#[test]
	fn a_big_frame_is_centred_on_the_tile_with_its_bottom_on_the_south_corner() {
		let camera = Camera {
			offset_x: 0,
			offset_y: 0,
			zoom: 1.0,
			width: 1280,
			height: 720,
		};
		// The stump of the biggest jumbo trees: frame 896 by 1024, image 82 by 227 at offset (405, 785).
		let rect =
			camera.sprite_rect((128.0, 384.0), (896.0, 1024.0), (405.0, 785.0), (82.0, 227.0));
		assert_eq!((rect.left, rect.top), (85.0, 209.0));
		// The image's bottom edge is the frame's bottom edge less the 12 rows the frame keeps under the stump:
		// the tile's south corner is at y 448.
		assert_eq!(rect.top + rect.height, 436.0);
	}

	#[test]
	fn the_player_stands_at_the_window_middle_and_56_units_lower() {
		let at = FollowedPosition {
			x: 50.5,
			y: 50.5,
			level: 0.0,
		};
		let camera = Camera::following(at, 1.0, 1280, 720);
		let feet = camera.exact_position(at.x, at.y, at.level);
		assert_eq!(feet, (640.0, 360.0 + 56.0));
	}
}
