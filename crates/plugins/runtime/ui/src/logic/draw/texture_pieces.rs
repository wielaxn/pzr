//! Parts of a texture at float positions, and the tiled draws made of them (spec/ui/drawing.md D19, D20).

use pz_assets::ResolvedTexture;

use super::colour::colour_bytes;
use super::cut::cut;
use super::quad_builder::{Texel, rectangle_quad};
use super::skip::LOWEST_ROW;
use crate::types::element_place::ElementPlace;
use crate::types::quad::Quad;
use crate::types::tint::Tint;

/// The most pieces one tiled draw makes; a box that would need more is not drawn past it.
const MOST_TILES: usize = 100_000;

/// A rectangle of the trimmed image in its own pixels (origin at its top-left) and the destination of that part.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PartCall {
	pub sub_x: i32,
	pub sub_y: i32,
	pub sub_width: i32,
	pub sub_height: i32,
	pub x: f64,
	pub y: f64,
	pub width: f64,
	pub height: f64,
	pub tint: Tint,
}

/// `DrawSubTextureRGBA` (D19): nothing when the element is hidden or any size is 0 or less. The part is clamped into the image and maps to the
/// matching part of the texture's region. The destination is the call's position plus the element's, its scroll and the texture offset, **not
/// cut**, at the size given; it is skipped when its bottom is above the screen or its top below row 4096. A fractional destination is rasterised
/// at pixel centres.
pub fn draw_sub_texture(
	place: &ElementPlace,
	texture: &ResolvedTexture,
	call: PartCall,
) -> Option<Quad> {
	if !place.visible
		|| call.sub_width <= 0
		|| call.sub_height <= 0
		|| call.width <= 0.0
		|| call.height <= 0.0
	{
		return None;
	}
	let colour = colour_bytes(call.tint)?;
	let (left, top) = place.exact_point(
		call.x + f64::from(texture.size.offset_x),
		call.y + f64::from(texture.size.offset_y),
	);
	if top + call.height < 0.0 || top > f64::from(LOWEST_ROW) {
		return None;
	}
	let texel = Texel::part(
		&texture.region,
		call.sub_x as f32,
		call.sub_y as f32,
		call.sub_width as f32,
		call.sub_height as f32,
	);
	Some(rectangle_quad(
		left as f32,
		top as f32,
		(left + call.width) as f32,
		(top + call.height) as f32,
		colour,
		Some(texel),
	))
}

/// Which axes a tiled draw repeats on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tiling {
	/// `DrawTextureTiled`: rows first, both axes.
	Both,
	/// `DrawTextureTiledX`: one row.
	Row,
	/// `DrawTextureTiledY`: one column.
	Column,
}

/// The box of a tiled draw.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TileBox {
	pub x: f64,
	pub y: f64,
	pub width: f64,
	pub height: f64,
	pub tint: Tint,
}

/// `DrawTextureTiled`, `...TiledX` and `...TiledY` (D20): the texture repeated at its trimmed size from the origin to fill the box, the last
/// repeat cut so nothing leaves the box; each repeat is a D19 draw (so the texture offset is added to every one).
pub fn draw_texture_tiled(
	place: &ElementPlace,
	texture: &ResolvedTexture,
	tiling: Tiling,
	area: TileBox,
) -> Vec<Quad> {
	let (tile_width, tile_height) = (f64::from(texture.size.width), f64::from(texture.size.height));
	if tile_width <= 0.0 || tile_height <= 0.0 || area.width <= 0.0 || area.height <= 0.0 {
		return Vec::new();
	}
	let mut quads = Vec::new();
	let mut down = 0.0;
	while down < area.height && quads.len() < MOST_TILES {
		let piece_height = tile_height.min(area.height - down);
		let mut across = 0.0;
		while across < area.width && quads.len() < MOST_TILES {
			let piece_width = tile_width.min(area.width - across);
			quads.extend(draw_sub_texture(
				place,
				texture,
				PartCall {
					sub_x: 0,
					sub_y: 0,
					sub_width: cut(piece_width),
					sub_height: cut(piece_height),
					x: area.x + across,
					y: area.y + down,
					width: piece_width,
					height: piece_height,
					tint: area.tint,
				},
			));
			if tiling == Tiling::Column {
				break;
			}
			across += tile_width;
		}
		if tiling == Tiling::Row {
			break;
		}
		down += tile_height;
	}
	quads
}

/// `DrawTextureTiledYOffset` (D20): for each row, the piece of the texture between its columns 0 and `w` (at most the texture's width)
/// **stretched** to the full width `w`; the first row starts inside the texture at row `y mod texture height`, so the pattern is anchored to the
/// screen's y.
pub fn draw_texture_tiled_y_offset(
	place: &ElementPlace,
	texture: &ResolvedTexture,
	area: TileBox,
) -> Vec<Quad> {
	let tile_height = texture.size.height;
	if tile_height <= 0 || texture.size.width <= 0 || area.width <= 0.0 || area.height <= 0.0 {
		return Vec::new();
	}
	let (_, screen_top) = place.cut_point(area.x, area.y);
	let columns = area.width.min(f64::from(texture.size.width));
	let mut quads = Vec::new();
	let mut start_row = screen_top.rem_euclid(tile_height);
	let mut down = 0.0;
	while down < area.height && quads.len() < MOST_TILES {
		let piece_height = f64::from(tile_height - start_row).min(area.height - down);
		quads.extend(draw_sub_texture(
			place,
			texture,
			PartCall {
				sub_x: 0,
				sub_y: start_row,
				sub_width: cut(columns).max(1),
				sub_height: cut(piece_height).max(1),
				x: area.x,
				y: area.y + down,
				width: area.width,
				height: piece_height,
				tint: area.tint,
			},
		));
		down += piece_height;
		start_row = 0;
	}
	quads
}

#[cfg(test)]
mod tests {
	use super::super::test_texture::axe;
	use super::*;

	fn area(
		width: f64,
		height: f64,
	) -> TileBox {
		TileBox {
			x: 460.0,
			y: 110.0,
			width,
			height,
			tint: Tint::white(1.0),
		}
	}

	/// D20 as measured: a tile pitch of 31 with the last repeats cut, and the offset (1, 1) added to every repeat.
	#[test]
	fn tiles_repeat_at_the_trimmed_size_and_the_last_ones_are_cut() {
		let quads =
			draw_texture_tiled(&ElementPlace::WINDOW, &axe(), Tiling::Both, area(100.0, 70.0));
		// 4 columns (31, 31, 31, 7) by 3 rows (31, 31, 8).
		assert_eq!(quads.len(), 12);
		assert_eq!(quads[0].corners[0], [461.0, 111.0]);
		assert_eq!(quads[3].corners[2][0] - quads[3].corners[0][0], 7.0);
		assert_eq!(quads[11].corners[2][1] - quads[11].corners[0][1], 8.0);
		// The cut repeat samples only the part of the image that fits.
		assert_eq!(quads[3].uvs[2][0], 207.0);
	}

	#[test]
	fn a_row_and_a_column_repeat_on_one_axis() {
		assert_eq!(
			draw_texture_tiled(&ElementPlace::WINDOW, &axe(), Tiling::Row, area(100.0, 70.0)).len(),
			4
		);
		assert_eq!(
			draw_texture_tiled(&ElementPlace::WINDOW, &axe(), Tiling::Column, area(100.0, 70.0))
				.len(),
			3
		);
	}

	/// D20 as measured: the offset form stretches one slice of the texture to the full width, starting at row `y mod height`.
	#[test]
	fn the_y_offset_form_stretches_each_row_and_starts_inside_the_texture() {
		let quads = draw_texture_tiled_y_offset(
			&ElementPlace::WINDOW,
			&axe(),
			TileBox {
				y: 113.0,
				..area(100.0, 70.0)
			},
		);
		// 113 mod 31 = 20: the first row is rows 20 to 30 of the texture (11 rows), then 31 and 28 more.
		assert_eq!(quads.len(), 3);
		assert_eq!(quads[0].uvs[0][1], 120.0);
		assert_eq!(quads[0].corners[2][0] - quads[0].corners[0][0], 100.0);
		assert_eq!(quads[0].corners[2][1] - quads[0].corners[0][1], 11.0);
	}

	/// D19 as measured: a destination at half a pixel is not cut, and the texture offset is added.
	#[test]
	fn a_sub_texture_destination_keeps_its_fraction() {
		let call = PartCall {
			sub_x: 14,
			sub_y: 0,
			sub_width: 16,
			sub_height: 14,
			x: 420.5,
			y: 110.5,
			width: 16.0,
			height: 14.0,
			tint: Tint::white(1.0),
		};
		let quad = draw_sub_texture(&ElementPlace::WINDOW, &axe(), call).unwrap();
		assert_eq!(quad.corners[0], [421.5, 111.5]);
		assert_eq!(quad.uvs[0], [214.0, 100.0]);
		let empty = PartCall {
			sub_width: 0,
			..call
		};
		assert!(draw_sub_texture(&ElementPlace::WINDOW, &axe(), empty).is_none());
	}
}
