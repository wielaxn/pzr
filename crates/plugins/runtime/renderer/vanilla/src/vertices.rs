//! The vertex data of the sprites of a frame: six vertices per sprite, thirty-three 32-bit words each.

use pz_render_shared::frame::{Piece, SpriteQuad};
use pz_render_shared::lighting::{LightShape, ObjectTint, SpriteLight};
use pz_render_shared::projection::{TILE_HEIGHT_UNITS, TILE_WIDTH_UNITS};

/// Words per vertex: position (2 floats), atlas texel (2), frame row, tile key, flat flag, the four corner colours of the light (4 packed words, see
/// `packed_light`), tie bias, alpha, faint tie bias, single depth flag, shift down, bilinear flag, the tree look (eight floats, see `tree_fields`),
/// the place of the corner in the light's shape (2 floats, see `light_place`), the two apex colours of a corner wall piece (see `packed_apex`) and the
/// tint of a highlighted object (four floats, see `tint_fields`).
pub const FLOATS_PER_VERTEX: usize = 33;
/// Bytes per vertex.
pub const VERTEX_BYTES: usize = FLOATS_PER_VERTEX * 4;
/// The mark in the top byte of the first packed colour that says the four colours lie on a floor tile's diamond, not on the sprite's rectangle.
const DIAMOND_MARK: u32 = 1 << 24;
/// The mark in the top byte of the third packed colour: the four colours are those of a corner wall piece's two ends and the apex words hold the
/// colours where its two halves meet.
const SPLIT_MARK: u32 = 1 << 24;
/// The mark in the top byte of the second packed colour: the vision polygon darkens the sprite where it lies in the shadow.
const VISION_SHADOW_MARK: u32 = 1 << 24;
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

/// What the shader is told of a highlighted object: the highlight colour and its strength; a sprite of no highlighted object gets a strength of zero, which
/// changes nothing.
fn tint_fields(light: &SpriteLight) -> [f32; 4] {
	light.tint.map_or([0.0; 4], ObjectTint::as_floats)
}

/// The four corner colours of a sprite's light, one word each: red in the low byte, then green and blue. The top byte of the first word marks a
/// light that lies on a floor tile's diamond, the top byte of the second a sprite the vision polygon darkens.
fn packed_light(light: &SpriteLight) -> [u32; 4] {
	let mut words = light.corners.map(|corner| corner.packed_red_low());
	if matches!(light.shape, LightShape::Diamond { .. }) {
		words[0] |= DIAMOND_MARK;
	}
	if light.in_vision_shadow {
		words[1] |= VISION_SHADOW_MARK;
	}
	if matches!(light.shape, LightShape::SplitRectangle { .. }) {
		words[2] |= SPLIT_MARK;
	}
	words
}

/// The colours at the top and the bottom of the line where the two halves of a corner wall piece meet; zero for any other light.
fn packed_apex(light: &SpriteLight) -> [u32; 2] {
	match light.shape {
		LightShape::SplitRectangle {
			apex_top,
			apex_bottom,
		} => [apex_top.packed_red_low(), apex_bottom.packed_red_low()],
		_ => [0, 0],
	}
}

/// Where a corner of the sprite's quad lies in the shape its light is spread over, 0 to 1 across it: the corner's own column and row for a
/// light on the sprite's rectangle; the position over the tile's 128 by 64 diamond for a floor, whatever part of the tile the trimmed picture covers.
fn light_place(
	light: &SpriteLight,
	position: [f32; 2],
	column: f32,
	row: f32,
) -> [f32; 2] {
	match light.shape {
		LightShape::Rectangle
		| LightShape::SplitRectangle {
			..
		} => [column, row],
		LightShape::Diamond {
			top_left,
		} => [
			(position[0] - top_left.0) / TILE_WIDTH_UNITS as f32,
			(position[1] - top_left.1) / TILE_HEIGHT_UNITS as f32,
		],
	}
}

/// Appends the six vertices of a sprite as little-endian words.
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
	let light = packed_light(&quad.light);
	let apex = packed_apex(&quad.light);
	let tint = tint_fields(&quad.light);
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
		let flag = |on: bool| {
			if on {
				1.0f32
			} else {
				0.0
			}
		};
		let place = light_place(&quad.light, position, column, row);
		let mut words = vec![
			position[0].to_bits(),
			position[1].to_bits(),
			texel[0].to_bits(),
			texel[1].to_bits(),
			frame_row.to_bits(),
			quad.tile_key.to_bits(),
			flag(quad.flat).to_bits(),
		];
		words.extend(light);
		words.extend(
			[
				quad.tie_bias_levels,
				quad.alpha,
				quad.faint_tie_bias_levels,
				flag(quad.single_depth),
				quad.shift_down_pixels,
				flag(quad.bilinear),
			]
			.map(f32::to_bits),
		);
		words.extend(tree.map(f32::to_bits));
		words.extend(place.map(f32::to_bits));
		words.extend(apex);
		words.extend(tint.map(f32::to_bits));
		for word in words {
			bytes.extend_from_slice(&word.to_le_bytes());
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use pz_render_shared::frame::AtlasRect;
	use pz_render_shared::lighting::Light;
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
			light: SpriteLight::uniform(Light::grey(128)),
			alpha: 0.75,
			shift_down_pixels: 0.0,
			bilinear: false,
			tree: None,
		}
	}

	fn words(bytes: &[u8]) -> Vec<u32> {
		bytes.as_chunks::<4>().0.iter().map(|b| u32::from_le_bytes(*b)).collect()
	}

	fn vertex(
		quad: &SpriteQuad,
		index: usize,
	) -> Vec<u32> {
		let mut bytes = Vec::new();
		push_quad(&mut bytes, quad);
		words(&bytes)[index * FLOATS_PER_VERTEX..(index + 1) * FLOATS_PER_VERTEX].to_vec()
	}

	fn float(word: u32) -> f32 {
		f32::from_bits(word)
	}

	#[test]
	fn a_quad_is_six_vertices_of_thirty_three_words() {
		let mut bytes = Vec::new();
		push_quad(&mut bytes, &quad());
		assert_eq!(bytes.len(), VERTICES_PER_QUAD as usize * VERTEX_BYTES);
		assert_eq!(VERTEX_BYTES, 132);
	}

	#[test]
	fn a_shifted_sprite_gets_one_more_row_and_texels_that_run_earlier() {
		let mut shifted = quad();
		shifted.shift_down_pixels = 0.5;
		let last = vertex(&shifted, 4);
		assert_eq!(float(last[1]), 27.0, "the quad is one pixel row taller");
		assert_eq!(float(last[3]), 206.5, "206 + 1 - 0.5 texels down");
		assert_eq!(float(last[15]), 0.5);
		assert_eq!(float(last[16]), 0.0);
	}

	#[test]
	fn the_far_corner_carries_the_far_position_texel_and_frame_row() {
		let last = vertex(&quad(), 4);
		let numbers: Vec<f32> = last[..7].iter().chain(&last[11..]).map(|w| float(*w)).collect();
		assert_eq!(
			numbers,
			[
				14.0, 26.0, 104.0, 206.0, 36.0, 5.0, 1.0, 0.25, 0.75, 0.125, 1.0, 0.0, 0.0, 1.0,
				1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0
			]
		);
	}

	#[test]
	fn the_four_corner_colours_are_packed_red_in_the_low_byte() {
		let mut lit = quad();
		lit.light = SpriteLight::wall([
			Light::new(1, 2, 3),
			Light::new(4, 5, 6),
			Light::new(7, 8, 9),
			Light::new(10, 11, 12),
		]);
		let first = vertex(&lit, 0);
		assert_eq!(&first[7..11], [0x0003_0201, 0x0006_0504, 0x0009_0807, 0x000c_0b0a]);
	}

	#[test]
	fn a_floor_is_marked_and_places_its_corners_over_the_tiles_diamond() {
		let mut floor = quad();
		floor.light = SpriteLight::floor([Light::FULL; 4], (6.0, 4.0));
		let near = vertex(&floor, 0);
		assert_eq!(near[7] >> 24, 1, "the diamond mark");
		assert_eq!((float(near[25]), float(near[26])), ((10.0 - 6.0) / 128.0, (20.0 - 4.0) / 64.0));
		let far = vertex(&floor, 4);
		assert_eq!((float(far[25]), float(far[26])), ((14.0 - 6.0) / 128.0, (26.0 - 4.0) / 64.0));
	}

	#[test]
	fn a_sprite_the_vision_polygon_darkens_is_marked_in_the_second_colour() {
		let mut floor = quad();
		floor.light = SpriteLight::floor([Light::FULL; 4], (6.0, 4.0)).darkened_by_vision();
		let near = vertex(&floor, 0);
		assert_eq!(near[8] >> 24, 1);
		assert_eq!(vertex(&quad(), 0)[8] >> 24, 0);
	}

	#[test]
	fn a_wall_places_its_corners_over_its_own_rectangle() {
		let mut wall = quad();
		wall.light = SpriteLight::wall([Light::FULL; 4]);
		assert_eq!(vertex(&wall, 0)[7] >> 24, 0);
		let far = vertex(&wall, 4);
		assert_eq!((float(far[25]), float(far[26])), (1.0, 1.0));
	}

	#[test]
	fn a_corner_piece_carries_the_colours_of_its_two_ends_and_of_the_apex() {
		let mut corner = quad();
		corner.light = SpriteLight::of_wall(pz_render_shared::lighting::WallLight::Corner(
			pz_render_shared::lighting::CornerPieceLight {
				left_top: Light::new(1, 0, 0),
				left_bottom: Light::new(2, 0, 0),
				apex_top: Light::new(3, 0, 0),
				apex_bottom: Light::new(4, 0, 0),
				right_top: Light::new(5, 0, 0),
				right_bottom: Light::new(6, 0, 0),
			},
		));
		let first = vertex(&corner, 0);
		assert_eq!(
			&first[7..11],
			[1, 5, 6 | SPLIT_MARK, 2],
			"left top, right top, right bottom, left bottom"
		);
		assert_eq!(&first[27..29], [3, 4], "the apex colours, top then bottom");
	}
}
