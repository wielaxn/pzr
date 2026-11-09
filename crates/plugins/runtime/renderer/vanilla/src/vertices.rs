//! The vertex data of the sprites of a frame: six vertices per sprite, twenty-two 32-bit floats each.

use pz_render_shared::frame::{Piece, SpriteQuad};

/// Floats per vertex: position (2), atlas texel (2), frame row, tile key, flat flag, light, tie bias, alpha, faint tie bias, single depth flag, shift down, bilinear flag, the tree look (eight floats, see `tree_fields`).
pub const FLOATS_PER_VERTEX: usize = 22;
/// Bytes per vertex.
pub const VERTEX_BYTES: usize = FLOATS_PER_VERTEX * 4;
/// Two triangles per sprite.
pub const VERTICES_PER_QUAD: u32 = 6;

/// The corners of a quad in the order its two triangles use them: (column, row) with 0 left/top and 1 right/bottom.
const CORNERS: [(f32, f32); 6] =
	[(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];

/// What the shader is told of a tree near the player: (fade value, crown value, the see-through zone applies, the outline is drawn) and
/// (the piece of a cut tree: 0 whole, 1 base, 2 leaves; the fade is a dissolve; the window's middle on the picture). A sprite that is
/// no tree near the player gets values that change nothing.
fn tree_fields(quad: &SpriteQuad) -> [f32; 8] {
	let flag = |on: bool| {
		if on {
			1.0
		} else {
			0.0
		}
	};
	match quad.tree {
		None => [1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
		Some(look) => [
			look.fade,
			look.crown,
			flag(look.zone),
			flag(look.outline),
			match look.piece {
				Piece::Whole => 0.0,
				Piece::Crown => 1.0,
				Piece::Trunk => 2.0,
			},
			flag(look.dissolve),
			look.zone_centre.0,
			look.zone_centre.1,
		],
	}
}

/// Appends the six vertices of a sprite as little-endian floats.
///
/// A sprite drawn lower than its whole-pixel place (`shift_down_pixels`, edges-and-shadows.md E3) gets one more row of pixels at the
/// bottom, which the shifted picture reaches into, and its texel coordinates run that much earlier, so the pixel row at `top + r` reads
/// the picture at `r + 0.5 - shift`.
pub fn push_quad(
	bytes: &mut Vec<u8>,
	quad: &SpriteQuad,
) {
	let rect = quad.rect;
	let atlas = quad.atlas;
	let shifted = quad.shift_down_pixels > 0.0;
	let extra_rows = if shifted {
		1.0
	} else {
		0.0
	};
	let tree = tree_fields(quad);
	let height = rect.height as f32 + extra_rows;
	let atlas_height = atlas.height as f32 + extra_rows;
	for (column, row) in CORNERS {
		let position =
			[rect.left as f32 + column * rect.width as f32, rect.top as f32 + row * height];
		let texel = [
			atlas.x as f32 + column * atlas.width as f32,
			atlas.y as f32 + row * atlas_height - quad.shift_down_pixels,
		];
		let frame_row =
			quad.frame_rows.0 + row * (quad.frame_rows.1 - quad.frame_rows.0 + extra_rows);
		let floats = [
			position[0],
			position[1],
			texel[0],
			texel[1],
			frame_row,
			quad.tile_key,
			if quad.flat {
				1.0
			} else {
				0.0
			},
			quad.light,
			quad.tie_bias_levels,
			quad.alpha,
			quad.faint_tie_bias_levels,
			if quad.single_depth {
				1.0
			} else {
				0.0
			},
			quad.shift_down_pixels,
			if quad.bilinear {
				1.0
			} else {
				0.0
			},
			tree[0],
			tree[1],
			tree[2],
			tree[3],
			tree[4],
			tree[5],
			tree[6],
			tree[7],
		];
		for value in floats {
			bytes.extend_from_slice(&value.to_le_bytes());
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use pz_render_shared::frame::AtlasRect;
	use pz_render_shared::projection::PixelRect;

	fn quad() -> SpriteQuad {
		SpriteQuad {
			rect: PixelRect {
				left: 10.0,
				top: 20.0,
				width: 4.0,
				height: 6.0,
			},
			atlas: AtlasRect {
				x: 100,
				y: 200,
				width: 4,
				height: 6,
			},
			frame_rows: (30.0, 36.0),
			tile_key: 5.0,
			tie_bias_levels: 0.25,
			faint_tie_bias_levels: 0.125,
			single_depth: true,
			flat: true,
			light: 0.5,
			alpha: 0.75,
			shift_down_pixels: 0.0,
			bilinear: false,
			tree: None,
		}
	}

	fn floats(bytes: &[u8]) -> Vec<f32> {
		bytes.as_chunks::<4>().0.iter().map(|b| f32::from_le_bytes(*b)).collect()
	}

	#[test]
	fn a_quad_is_six_vertices_of_twenty_two_floats() {
		let mut bytes = Vec::new();
		push_quad(&mut bytes, &quad());
		assert_eq!(bytes.len(), VERTICES_PER_QUAD as usize * VERTEX_BYTES);
	}

	#[test]
	fn a_shifted_sprite_gets_one_more_row_and_texels_that_run_earlier() {
		let mut shifted = quad();
		shifted.shift_down_pixels = 0.5;
		let mut bytes = Vec::new();
		push_quad(&mut bytes, &shifted);
		let all = floats(&bytes);
		let last = &all[4 * FLOATS_PER_VERTEX..5 * FLOATS_PER_VERTEX];
		assert_eq!(last[1], 27.0, "the quad is one pixel row taller");
		assert_eq!(last[3], 206.5, "206 + 1 - 0.5 texels down");
		assert_eq!(last[12], 0.5);
		assert_eq!(last[13], 0.0);
	}

	#[test]
	fn the_far_corner_carries_the_far_position_texel_and_frame_row() {
		let mut bytes = Vec::new();
		push_quad(&mut bytes, &quad());
		let all = floats(&bytes);
		let last = &all[4 * FLOATS_PER_VERTEX..5 * FLOATS_PER_VERTEX];
		assert_eq!(
			last,
			[
				14.0, 26.0, 104.0, 206.0, 36.0, 5.0, 1.0, 0.5, 0.25, 0.75, 0.125, 1.0, 0.0, 0.0,
				1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0
			]
		);
	}
}
