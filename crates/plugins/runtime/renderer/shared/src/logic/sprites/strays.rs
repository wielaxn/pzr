//! Stray pixels of sprite art (registry Q070): a pixel that the sprite paints solid but its depth picture leaves out, in the middle of
//! drawn depth pixels. The renderer does not draw a pixel without depth, so the wall behind shows through it as a speck (the top rail
//! of the plastic chair). The rule looks for the shape, never for a list of pixels.

const OPAQUE: u8 = 255;
/// The depth picture's "not drawn" level.
const NO_DEPTH: u8 = 0;
const RGBA_BYTES: usize = 4;
/// The eight neighbours of a pixel, as (column, row) steps.
const AROUND: [(i64, i64); 8] =
	[(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)];

/// The depth picture with its single-pixel holes filled, or `None` when it has none.
///
/// A hole is a pixel that is fully opaque in `rgba` and not drawn in `depth`, whose eight neighbours all lie inside the sprite and are
/// all drawn. It takes the middle value of its neighbours' depths.
pub fn close_depth_holes(
	rgba: &[u8],
	depth: &[u8],
	width: u32,
	height: u32,
) -> Option<Vec<u8>> {
	let (width, height) = (i64::from(width), i64::from(height));
	let mut closed: Option<Vec<u8>> = None;
	for row in 1..height - 1 {
		for column in 1..width - 1 {
			let index = (row * width + column) as usize;
			if depth[index] != NO_DEPTH || rgba[index * RGBA_BYTES + 3] != OPAQUE {
				continue;
			}
			if let Some(level) = depth_around(depth, width, column, row) {
				closed.get_or_insert_with(|| depth.to_vec())[index] = level;
			}
		}
	}
	closed
}

/// The middle depth of the eight neighbours, when every one of them is drawn.
fn depth_around(
	depth: &[u8],
	width: i64,
	column: i64,
	row: i64,
) -> Option<u8> {
	let mut levels = [NO_DEPTH; 8];
	for (slot, (dx, dy)) in levels.iter_mut().zip(AROUND) {
		*slot = depth[((row + dy) * width + column + dx) as usize];
		if *slot == NO_DEPTH {
			return None;
		}
	}
	levels.sort_unstable();
	Some(levels[levels.len() / 2])
}

#[cfg(test)]
mod tests {
	use super::*;

	fn opaque_picture(
		width: u32,
		height: u32,
	) -> Vec<u8> {
		vec![OPAQUE; (width * height) as usize * RGBA_BYTES]
	}

	#[test]
	fn a_solid_pixel_without_depth_inside_drawn_depth_is_given_its_neighbours_depth() {
		let rgba = opaque_picture(5, 5);
		let mut depth = vec![100u8; 25];
		depth[12] = 0;
		let closed = close_depth_holes(&rgba, &depth, 5, 5).unwrap();
		assert_eq!(closed[12], 100);
		assert_eq!(depth[12], 0);
	}

	#[test]
	fn the_middle_of_the_neighbours_is_taken_on_a_slope() {
		let rgba = opaque_picture(3, 3);
		let depth = [10, 20, 30, 40, 0, 60, 70, 80, 90];
		let closed = close_depth_holes(&rgba, &depth, 3, 3).unwrap();
		assert_eq!(closed[4], 60);
	}

	#[test]
	fn a_transparent_pixel_an_edge_pixel_or_a_wider_gap_is_left_alone() {
		let mut rgba = opaque_picture(5, 5);
		let mut depth = vec![100u8; 25];
		depth[12] = 0;
		rgba[12 * RGBA_BYTES + 3] = 200;
		assert!(close_depth_holes(&rgba, &depth, 5, 5).is_none());
		let rgba = opaque_picture(5, 5);
		let mut at_the_border = vec![100u8; 25];
		at_the_border[2] = 0;
		assert!(close_depth_holes(&rgba, &at_the_border, 5, 5).is_none());
		let mut two_wide = vec![100u8; 25];
		two_wide[12] = 0;
		two_wide[13] = 0;
		assert!(close_depth_holes(&rgba, &two_wide, 5, 5).is_none());
	}
}
