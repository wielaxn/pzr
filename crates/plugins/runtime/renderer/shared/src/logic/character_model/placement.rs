//! Where the body stands in the world picture: the stock's model camera as a map from a point of the body to a pixel and a depth key.
//!
//! The camera of `spec/render/models-scene.md` MS3 reproduces the tile projection, so it is written here as the projection itself: a body unit
//! (the mesh is about one unit tall) is `BODY_UNIT_TILES` tiles, a tile along x moves a point 64 pixels right and 32 down, a height unit lifts
//! it `PIXELS_PER_HEIGHT_UNIT` pixels (MS4: one body unit is 117.6 pixels at zoom 1), and the depth key of a point is the key of the tile
//! projection, `x + y + 2 z`, counted from the feet (MS6).

use super::body_model::BodySex;
use crate::character::depth::{BODY_BEHIND_FEET_KEYS, FEET_PLANE_KEY};

/// Tiles in one unit of the body mesh (MS3: the model scale 1.5).
pub const BODY_UNIT_TILES: f32 = 1.5;
/// Pixels a tile along x or y moves a point across, and down (`projection.md` W1).
const HALF_TILE_WIDTH_PIXELS: f32 = 64.0;
const HALF_TILE_HEIGHT_PIXELS: f32 = 32.0;
/// One level up is this many height units, and lifts a point 192 pixels (MS3, MS4: 2.44949, so 78.38 pixels per height unit).
const HEIGHT_UNITS_PER_LEVEL: f32 = 2.449_49;
const LEVEL_PIXELS: f32 = 192.0;
const PIXELS_PER_HEIGHT_UNIT: f32 = LEVEL_PIXELS / HEIGHT_UNITS_PER_LEVEL;
/// A level is two keys of depth (`draw-order.md` O2).
const KEYS_PER_LEVEL: f32 = 2.0;

/// The way the mesh's z axis points relative to the way the character faces: +1 when mesh +z is the front, -1 when it is the back.
/// (Measured on the stock bodies: the toes of the feet reach out along mesh -z of the heel, `placement::tests`.)
pub const FRONT_OF_MESH: f32 = -1.0;
/// The same for x: +1 when mesh +x is the character's right-hand side (viewed from above with north up, a character facing east has south on its right).
pub const RIGHT_OF_MESH: f32 = -1.0;

/// A point of the world picture: pixels from its top-left corner (zoom-1 pixels) and the depth key counted from the frame's smallest key.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PixelsAndKey {
	pub x: f32,
	pub y: f32,
	pub key: f32,
}

/// Where a body stands: the pixel of its feet in the world picture, the key of the feet's place in the world (`x + y + 2 z` of the float
/// position) and the angle it faces.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BodyPlacement {
	pub feet_pixel: (f32, f32),
	/// `x + y + 2 z` of the feet in the world, not counted from anything.
	pub feet_key: f64,
	/// East is 0 and south a quarter turn (radians), as the movement and animation specs count the body angle.
	pub angle: f32,
	pub sex: BodySex,
	/// Where the picture's top-left corner lies in the world, in zoom-1 pixels. The picture is a window's or a larger canvas's; the body's place
	/// in the world is the feet pixel plus this, which is the same in every picture that holds the body (the signature uses it).
	pub origin: (i64, i64),
}

impl BodyPlacement {
	/// The three rows of the map from a posed body-space point `(x, y, z, 1)` to (pixel x, pixel y, key): the key counted from `smallest_key`, with
	/// the offset of the stock body behind the feet plane (MS7: the body lies `BODY_BEHIND_FEET_KEYS` behind the plane of MS6, which is
	/// `FEET_PLANE_KEY` in front of the feet's own key).
	pub fn rows(
		&self,
		smallest_key: i32,
	) -> [[f32; 4]; 3] {
		let (sin, cos) = self.angle.sin_cos();
		// the character's front and right-hand directions on the ground, in tiles per body unit
		let front = (cos, sin);
		let right = (-sin, cos);
		let from_z = (front.0 * FRONT_OF_MESH, front.1 * FRONT_OF_MESH);
		let from_x = (right.0 * RIGHT_OF_MESH, right.1 * RIGHT_OF_MESH);
		let across = |d: (f32, f32)| HALF_TILE_WIDTH_PIXELS * BODY_UNIT_TILES * (d.0 - d.1);
		let down = |d: (f32, f32)| HALF_TILE_HEIGHT_PIXELS * BODY_UNIT_TILES * (d.0 + d.1);
		let keys = |d: (f32, f32)| BODY_UNIT_TILES * (d.0 + d.1);
		let lift_pixels = PIXELS_PER_HEIGHT_UNIT * BODY_UNIT_TILES;
		let lift_keys = KEYS_PER_LEVEL * BODY_UNIT_TILES / HEIGHT_UNITS_PER_LEVEL;
		let key_base = (self.feet_key - f64::from(smallest_key)) as f32 + FEET_PLANE_KEY
			- BODY_BEHIND_FEET_KEYS;
		[
			[across(from_x), 0.0, across(from_z), self.feet_pixel.0],
			[down(from_x), -lift_pixels, down(from_z), self.feet_pixel.1],
			[keys(from_x), lift_keys, keys(from_z), key_base],
		]
	}

	/// Where a posed body-space point stands on the ground against the character's place, in tiles: across its facing (positive to its right) and
	/// along it (positive ahead).
	pub fn ground_across_and_along(
		&self,
		point: [f32; 3],
	) -> (f32, f32) {
		(BODY_UNIT_TILES * point[0] * RIGHT_OF_MESH, BODY_UNIT_TILES * point[2] * FRONT_OF_MESH)
	}

	/// The map applied to a posed point.
	pub fn project(
		&self,
		point: [f32; 3],
		smallest_key: i32,
	) -> PixelsAndKey {
		let rows = self.rows(smallest_key);
		let apply =
			|row: [f32; 4]| row[0] * point[0] + row[1] * point[1] + row[2] * point[2] + row[3];
		PixelsAndKey {
			x: apply(rows[0]),
			y: apply(rows[1]),
			key: apply(rows[2]),
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn standing(angle: f32) -> BodyPlacement {
		BodyPlacement {
			feet_pixel: (640.0, 416.0),
			feet_key: 300.0,
			angle,
			sex: BodySex::Male,
			origin: (0, 0),
		}
	}

	#[test]
	fn a_body_unit_of_height_is_117_6_pixels_and_1_2247_keys() {
		let feet = standing(0.0).project([0.0; 3], 0);
		let head = standing(0.0).project([0.0, 1.0, 0.0], 0);
		assert!((feet.y - head.y - 117.57).abs() < 0.05, "{} pixels", feet.y - head.y);
		assert!((head.key - feet.key - 1.2247).abs() < 1e-3, "{} keys", head.key - feet.key);
		assert_eq!(head.x, feet.x);
	}

	#[test]
	fn the_feet_land_on_the_feet_pixel_at_the_stock_depth_offset() {
		let feet = standing(1.0).project([0.0; 3], 100);
		assert_eq!((feet.x, feet.y), (640.0, 416.0));
		assert!((feet.key - (200.0 + FEET_PLANE_KEY - BODY_BEHIND_FEET_KEYS)).abs() < 1e-4);
	}

	#[test]
	fn a_step_forward_of_the_character_moves_like_a_step_along_the_ground_it_faces() {
		// facing east (angle 0): one tile forward is one tile along x: 64 pixels right, 32 down, one key nearer.
		// The mesh front is mesh z times FRONT_OF_MESH, so one tile is 1/1.5 body units along z * FRONT_OF_MESH.
		let step = 1.0 / BODY_UNIT_TILES * FRONT_OF_MESH;
		let there = standing(0.0).project([0.0, 0.0, step], 0);
		let here = standing(0.0).project([0.0; 3], 0);
		assert!((there.x - here.x - 64.0).abs() < 1e-3);
		assert!((there.y - here.y - 32.0).abs() < 1e-3);
		assert!((there.key - here.key - 1.0).abs() < 1e-4);
	}

	#[test]
	fn facing_south_a_step_forward_goes_down_the_screen_to_the_left() {
		// south is plus y: 64 pixels left, 32 down
		let step = 1.0 / BODY_UNIT_TILES * FRONT_OF_MESH;
		let there = standing(std::f32::consts::FRAC_PI_2).project([0.0, 0.0, step], 0);
		let here = standing(std::f32::consts::FRAC_PI_2).project([0.0; 3], 0);
		assert!((there.x - here.x + 64.0).abs() < 1e-3, "{}", there.x - here.x);
		assert!((there.y - here.y - 32.0).abs() < 1e-3);
	}

	#[test]
	fn the_right_hand_of_a_character_facing_east_is_south() {
		let step = 1.0 / BODY_UNIT_TILES * RIGHT_OF_MESH;
		let there = standing(0.0).project([step, 0.0, 0.0], 0);
		let here = standing(0.0).project([0.0; 3], 0);
		// one tile south: 64 pixels left, 32 down
		assert!((there.x - here.x + 64.0).abs() < 1e-3);
		assert!((there.y - here.y - 32.0).abs() < 1e-3);
	}
}
