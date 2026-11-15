//! The placeholder character as one placed sprite of the world picture.

use crate::frame::PlacedSprite;
use crate::lighting::SpriteLight;
use crate::projection::{Camera, PixelRect};
use crate::scene::Facing;
use crate::world::DrawPass;

use super::depth::depth_shift_levels;
use super::picture::PlaceholderPictures;
use super::shape::{BODY_HEIGHT_PIXELS, BODY_LEFT_OF_FEET, BODY_TOP_ABOVE_FEET, BODY_WIDTH_PIXELS};

/// How far the capsule's tile is moved along the diagonal (x less, y more by this many squares): the tile keeps the depth key of the
/// feet but gets a stencil number that no tile near the feet has, so the capsule is never refused where the feet's own tile drew (the
/// stencil number of a tile is `1 + (x + 15 y + 7 z) mod 255`, and this moves it by 14 times this many squares: 126, far from the
/// -48 to +48 of the squares around).
pub const STENCIL_SHIFT_SQUARES: i32 = 9;
/// The capsule is drawn at full strength: the light of characters is `lighting-draw.md` LD8, not built yet.
const FULLY_LIT: SpriteLight = SpriteLight::FULL;
/// The capsule is drawn whole.
const OPAQUE: f32 = 1.0;

/// The capsule of a character at `position` (x and y in squares, the level) `height` levels above that level, facing `facing`, in the world
/// picture of `camera`; the depth is that of the height.
pub fn placeholder_sprite(
	position: (f64, f64, i32),
	height: f64,
	facing: Facing,
	camera: &Camera,
	pictures: &PlaceholderPictures,
) -> PlacedSprite {
	let level = f64::from(position.2);
	let feet = camera.exact_position(position.0, position.1, level + height);
	// pzr:dev D500 the character's depth against the world is that of its height above the level (a stairs, a fall), not of the whole level; no stock picture decides the rule
	let drawn_at = (position.0, position.1, level + height);
	let own_tile = (position.0.floor() as i32, position.1.floor() as i32, position.2);
	PlacedSprite {
		image: pictures.of(facing),
		tile: (own_tile.0 - STENCIL_SHIFT_SQUARES, own_tile.1 + STENCIL_SHIFT_SQUARES, own_tile.2),
		first_in_tile: true,
		pass: DrawPass::Ordinary,
		alpha: OPAQUE,
		lamp_glow: false,
		late_shifted: false,
		rect: PixelRect {
			left: feet.0.round() - f64::from(BODY_LEFT_OF_FEET),
			top: feet.1.round() - f64::from(BODY_TOP_ABOVE_FEET),
			width: f64::from(BODY_WIDTH_PIXELS),
			height: f64::from(BODY_HEIGHT_PIXELS),
		},
		light: FULLY_LIT,
		tree: None,
		depth_shift_levels: depth_shift_levels(drawn_at, own_tile),
		model_signature: 0,
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::projection::FollowedPosition;

	fn camera_at(
		x: f64,
		y: f64,
		zoom: f64,
	) -> Camera {
		Camera::following(
			FollowedPosition {
				x,
				y,
				level: 0.0,
			},
			zoom,
			1280,
			720,
		)
		.world_picture()
	}

	#[test]
	fn the_capsule_stands_on_the_feet_pixel_of_the_stock_camera() {
		// The stock feet pixel at zoom 1 in a 1280 by 720 window is (640, 416) (projection C1, C3; `check_charsize.py`).
		let sprite = placeholder_sprite(
			(10693.5, 9372.5, 0),
			0.0,
			Facing::South,
			&camera_at(10693.5, 9372.5, 1.0),
			&PlaceholderPictures::new(),
		);
		let feet_column = sprite.rect.left + f64::from(BODY_LEFT_OF_FEET);
		let feet_row = sprite.rect.top + f64::from(BODY_TOP_ABOVE_FEET);
		assert!((feet_column - 640.0).abs() <= 1.0, "feet column {feet_column}");
		assert!((feet_row - 416.0).abs() <= 1.0, "feet row {feet_row}");
	}

	#[test]
	fn the_body_box_is_the_stocks_at_zoom_one() {
		let sprite = placeholder_sprite(
			(50.5, 60.5, 0),
			0.0,
			Facing::East,
			&camera_at(50.5, 60.5, 1.0),
			&PlaceholderPictures::new(),
		);
		let (feet_column, feet_row) = (640.0, 416.0);
		let left = sprite.rect.left - feet_column;
		let right = sprite.rect.left + sprite.rect.width - 1.0 - feet_column;
		let top = sprite.rect.top - feet_row;
		let bottom = sprite.rect.top + sprite.rect.height - 1.0 - feet_row;
		// check_charfaces.py: x -21..+20 (E), rows -114..-5; check_charsize.py at zoom 1: x -25..+23 with the arms of the walking pose.
		assert!((left + 21.0).abs() <= 1.0 && (right - 20.0).abs() <= 1.0, "x {left}..{right}");
		assert!((top + 113.0).abs() <= 1.0 && (bottom + 5.0).abs() <= 1.0, "rows {top}..{bottom}");
	}

	#[test]
	fn the_world_picture_is_in_zoom_one_pixels_so_the_window_shows_it_scaled_by_the_zoom() {
		// At zoom 2 the world picture is twice the window, the capsule keeps its 42 by 109 pixels and the final pass halves them:
		// 21 by 54.5 window pixels, the stock's 105 / zoom rows (`check_charsize.py`: height 53 at zoom 2, x zoom 106).
		for (zoom, stock_rows) in [(1.25, 85.0), (1.5, 70.0), (2.0, 53.0), (2.5, 42.0)] {
			let sprite = placeholder_sprite(
				(50.5, 60.5, 0),
				0.0,
				Facing::South,
				&camera_at(50.5, 60.5, zoom),
				&PlaceholderPictures::new(),
			);
			let window_rows = sprite.rect.height / zoom;
			assert!(
				(window_rows - stock_rows).abs() <= 0.12 * stock_rows,
				"zoom {zoom}: {window_rows} against {stock_rows}"
			);
			let feet_row = (sprite.rect.top + f64::from(BODY_TOP_ABOVE_FEET)) / zoom;
			let stock_feet_row = 360.0 + 56.0 / zoom;
			assert!(
				(feet_row - stock_feet_row).abs() <= 1.0 / zoom + 0.5,
				"zoom {zoom}: feet row {feet_row} against {stock_feet_row}"
			);
		}
	}

	#[test]
	fn the_capsule_has_a_stencil_number_that_no_square_around_the_feet_has() {
		let id = |x: i32, y: i32| (x + 15 * y).rem_euclid(255);
		let capsule = id(-STENCIL_SHIFT_SQUARES, STENCIL_SHIFT_SQUARES);
		for dx in -5..=5 {
			for dy in -5..=5 {
				assert_ne!(id(dx, dy), capsule, "square ({dx}, {dy}) shares the capsule's number");
			}
		}
	}

	/// A character half a level above the floor of its level stands 96 units (half of 192) higher on the screen, in the tile of the level, and
	/// one key nearer (two keys a level).
	#[test]
	fn the_capsule_is_lifted_by_its_height_above_the_level() {
		let camera = camera_at(100.5, 200.5, 1.0);
		let pictures = PlaceholderPictures::new();
		let on_floor =
			placeholder_sprite((100.5, 200.5, 0), 0.0, Facing::South, &camera, &pictures);
		let lifted = placeholder_sprite((100.5, 200.5, 0), 0.5, Facing::South, &camera, &pictures);
		assert_eq!(on_floor.rect.top - lifted.rect.top, 96.0);
		assert_eq!(on_floor.rect.left, lifted.rect.left);
		assert_eq!(on_floor.tile, lifted.tile);
		assert!(lifted.depth_shift_levels > on_floor.depth_shift_levels);
	}

	#[test]
	fn the_capsule_keeps_the_depth_key_of_the_feet_tile() {
		let sprite = placeholder_sprite(
			(100.5, 200.5, 1),
			0.0,
			Facing::North,
			&camera_at(100.5, 200.5, 1.0),
			&PlaceholderPictures::new(),
		);
		assert_eq!(sprite.tile.0 + sprite.tile.1 + 2 * sprite.tile.2, 100 + 200 + 2);
	}
}
