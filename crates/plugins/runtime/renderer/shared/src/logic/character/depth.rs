//! Where the placeholder body lies in depth against the tiles.
//!
//! The stock body is drawn by the 3D model pass with a depth of its own (`spec/render/models-scene.md` MS6, MS7): a body pixel `u` rows above
//! the feet has the key `x + y + 2 z + FEET_PLANE_KEY + 2 u / 192 - BODY_BEHIND_FEET_KEYS`, where `x`, `y`, `z` are the feet's place
//! (the key of a tile pixel is `x + y + 2 z + 4 (1 - grey / 255)`, `draw-order.md` O2; larger is nearer). The capsule is an upright slab:
//! every pixel of a column has the depth of its row, whatever the shape of the body there.
//!
//! The tile sprites count depth in levels, 64 to a key (`draw-order.md` O2a). A sprite has a whole tile, a depth picture of 0 to 255 levels
//! and one shift in levels. The picture holds `2 u / 192` keys as `(255 - grey)` levels; the shift holds the feet's place inside their
//! tile and the offset of the body behind the feet plane.

/// Levels in one key of depth (`draw-order.md` O2a: one tile step is 64 levels).
pub const LEVELS_PER_KEY: f32 = 64.0;
/// The key a body pixel on the feet row has beyond the feet's `x + y + 2 z`: the model depth of the stock puts it a hair in front of the
/// feet plane (`models-scene.md` MS7: "MS6 predicts a = 0.069").
pub const FEET_PLANE_KEY: f32 = 0.069;
/// How far behind the feet plane the body lies against the tiles, in keys. MS7 measured 0.8 to 1.3 against low cut-away wall stubs, which have a
/// depth of their own, and its full-height pieces of the `r_order` scene put the wall in front down to a key 0.94 behind the feet. The stock frames
/// of a real house wall (run `charwall-1`: the player 0.3, 0.5, 0.95, 1.5 and 1.95 squares in front of a siding wall with a utility box and pipes)
/// and of a barbecue grill, a table and chairs (run `charobj-1`) show the character whole in front of them wherever it stands in front, as the
/// derived rule of MS6 puts it (the body at its feet plane, offset 0). So the offset is 0; the first slice used the stub figure 1.1 and drew
/// the character behind walls, boxes, pipes and chairs it stands in front of. The runs `chararound-2p`, `-3` and `-4` (real fences and house walls on
/// both sides, trees, hedges, bushes, stumps; 173 places, `tools/parity/render_char_depth`) fit the offset again: -0.1, 0, 0.1, 0.2, 0.3 and 0.5 give 5, 4, 7,
/// 18, 29 and 37 bands of the body more than half apart from the stock's, so 0 stays, at every place of the square and for the north and the west pieces.
pub const BODY_BEHIND_FEET_KEYS: f32 = 0.0;
/// One row of the picture is `2 / 192` keys of height (a level is 192 rows and two keys, `projection.md` W1).
const KEYS_PER_ROW: f32 = 2.0 / 192.0;
/// A row of the picture up the screen is a floor point `1 / 32` of a key farther back (a key is 32 rows along the ground, `projection.md` W1).
const FLOOR_KEYS_PER_ROW: f32 = 1.0 / 32.0;
/// How far in front of the floor under it a body pixel stays, in keys (a little over one level of depth).
const FLOOR_CLEARANCE_KEYS: f32 = 0.02;

/// The levels a body pixel `rows` above the feet row lies in front of the lowest key of the body: the measured upright plane, but never
/// behind the floor at that pixel. The stock's floors never hide the body's feet (the bounding box of the idle body reaches 5 rows above
/// the feet row on any floor, `check_charfaces.py`), and the floors of ours write depth like every other sprite, so the lowest 25 rows,
/// where the plane lies behind the floor, follow the floor instead.
fn levels_of_rows(rows: u32) -> f32 {
	let rows = rows as f32;
	let plane = rows * KEYS_PER_ROW;
	// pzr:dev D094 the lowest rows follow the floor under them instead of the measured plane, so the feet are not cut off by the floor's own depth
	let floor =
		BODY_BEHIND_FEET_KEYS - FEET_PLANE_KEY - rows * FLOOR_KEYS_PER_ROW + FLOOR_CLEARANCE_KEYS;
	plane.max(floor) * LEVELS_PER_KEY
}

/// The grey of the depth picture at `rows` above the feet row: `255 - grey` is the number of levels the row lies in front of the feet
/// row's lowest key.
pub fn depth_grey_of_rows(rows: u32) -> u8 {
	255 - (levels_of_rows(rows).round() as u32).min(254) as u8
}

/// The key of the feet row of the body beyond its tile's key: the position inside the tile, the plane of the model depth and the offset
/// behind the feet, in keys.
pub fn feet_row_key_in_tile(
	position: (f64, f64, f64),
	tile: (i32, i32, i32),
) -> f32 {
	let inside_x = position.0 - f64::from(tile.0);
	let inside_y = position.1 - f64::from(tile.1);
	let inside_z = position.2 - f64::from(tile.2);
	(inside_x + inside_y + 2.0 * inside_z) as f32 + FEET_PLANE_KEY - BODY_BEHIND_FEET_KEYS
}

/// The shift in levels that puts the capsule's picture at the body's depth, for a tile that is the feet's own.
pub fn depth_shift_levels(
	position: (f64, f64, f64),
	tile: (i32, i32, i32),
) -> f32 {
	feet_row_key_in_tile(position, tile) * LEVELS_PER_KEY
}

#[cfg(test)]
mod tests {
	use super::*;

	/// The key of the body pixel `rows` above the feet row, in the units of a tile pixel's key (`x + y + 2 z + ...`).
	fn body_key(
		position: (f64, f64, f64),
		rows: u32,
	) -> f64 {
		let tile =
			(position.0.floor() as i32, position.1.floor() as i32, position.2.floor() as i32);
		let tile_key = f64::from(tile.0 + tile.1 + 2 * tile.2);
		let shift = f64::from(depth_shift_levels(position, tile));
		let picture = f64::from(255 - depth_grey_of_rows(rows));
		tile_key + (shift + picture) / f64::from(LEVELS_PER_KEY)
	}

	#[test]
	fn above_the_feet_the_body_lies_behind_the_feet_plane_by_the_measured_offset() {
		let position = (100.5, 200.5, 0.0);
		let rows = 60;
		let want = 301.0
			+ f64::from(FEET_PLANE_KEY - BODY_BEHIND_FEET_KEYS)
			+ f64::from(rows) * 2.0 / 192.0;
		assert!((body_key(position, rows) - want).abs() < 1.0 / 64.0);
	}

	#[test]
	fn above_the_feet_each_row_up_is_two_192nds_of_a_key_nearer() {
		let position = (100.25, 200.75, 1.0);
		let low = body_key(position, 30);
		for rows in [50, 80, 113] {
			let expected = f64::from(rows - 30) * 2.0 / 192.0;
			assert!((body_key(position, rows) - low - expected).abs() < 1.0 / 64.0, "{rows} rows");
		}
	}

	#[test]
	fn no_row_of_the_body_lies_behind_the_floor_it_stands_on() {
		// The floor point under a body pixel `rows` above the feet row is `rows / 32` of a key behind the feet's own key.
		let position = (100.5, 200.5, 0.0);
		let feet_key = 100.5 + 200.5;
		for rows in 5..=113 {
			let floor_key = feet_key - f64::from(rows) / 32.0;
			assert!(body_key(position, rows) >= floor_key, "{rows} rows");
		}
	}

	#[test]
	fn the_depth_does_not_depend_on_which_tile_holds_the_feet() {
		let position = (100.9, 200.1, 0.0);
		let own = (100, 200, 0);
		let other = (99, 202, 0);
		let key = |tile: (i32, i32, i32)| {
			f64::from(tile.0 + tile.1 + 2 * tile.2)
				+ f64::from(depth_shift_levels(position, tile) / LEVELS_PER_KEY)
		};
		assert!((key(own) - key(other)).abs() < 1e-5);
	}

	#[test]
	fn a_picture_of_the_tallest_row_stays_inside_a_depth_picture() {
		assert!(depth_grey_of_rows(113) > 150);
		assert!(depth_grey_of_rows(5) > 150);
		assert!(depth_grey_of_rows(113) < depth_grey_of_rows(60), "higher up is nearer");
	}
}
