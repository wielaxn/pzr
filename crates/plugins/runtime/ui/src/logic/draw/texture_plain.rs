//! Textures drawn at their own size, stretched, by corners, scaled by one factor, mirrored or cut by fractions (spec/ui/drawing.md D11 to D14,
//! D21). The texture's picture is its trimmed image; its offsets are the margin the trim took off at the left and top.

use pz_assets::ResolvedTexture;

use super::colour::colour_bytes;
use super::cut::{cut, cut_product};
use super::quad_builder::{Texel, corner_quad, rectangle_quad};
use super::skip::is_off_screen;
use crate::types::element_place::ElementPlace;
use crate::types::quad::Quad;
use crate::types::tint::Tint;

/// How many decimals the texture coordinates of a fraction slice keep (D21).
const SLICE_DECIMALS: f64 = 1000.0;

/// `DrawTexture(tex, x, y, alpha)` and the colour forms (D11): the trimmed image at its own size, placed so a trimmed sprite appears where its
/// untrimmed frame would put it. Skipped when it lies above the screen or below row 4096.
pub fn draw_texture(
	place: &ElementPlace,
	texture: &ResolvedTexture,
	x: f64,
	y: f64,
	tint: Tint,
) -> Option<Quad> {
	if !place.visible {
		return None;
	}
	let colour = colour_bytes(tint)?;
	let size = texture.size;
	let (left, top) = place.cut_point(x + f64::from(size.offset_x), y + f64::from(size.offset_y));
	if is_off_screen(top, size.height) {
		return None;
	}
	Some(rectangle_quad(
		left as f32,
		top as f32,
		(left + size.width) as f32,
		(top + size.height) as f32,
		colour,
		Some(Texel::whole(&texture.region)),
	))
}

/// `DrawTextureScaled(tex, x, y, w, h, alpha)` and the colour forms (D12): the trimmed image fills the box from its origin, without the
/// offsets. The form with four numbers for the colour skips off-screen boxes; the one with an alpha only has no skip.
pub fn draw_texture_scaled(
	place: &ElementPlace,
	texture: &ResolvedTexture,
	call: ScaledCall,
) -> Option<Quad> {
	if !place.visible {
		return None;
	}
	let colour = colour_bytes(call.tint)?;
	let (left, top) = place.cut_point(call.x, call.y);
	let (width, height) = (cut(call.width), cut(call.height));
	if call.skips_off_screen && is_off_screen(top, height) {
		return None;
	}
	Some(rectangle_quad(
		left as f32,
		top as f32,
		(left + width) as f32,
		(top + height) as f32,
		colour,
		Some(Texel::whole(&texture.region)),
	))
}

/// The arguments of a stretched draw.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScaledCall {
	pub x: f64,
	pub y: f64,
	pub width: f64,
	pub height: f64,
	pub tint: Tint,
	pub skips_off_screen: bool,
}

/// The four-corner draw (D13): the corners are in window coordinates, the engine adds nothing (no element position, no scroll, no visibility
/// check, no skip) and does not cut them. The texture maps corner to corner: top-left, top-right, bottom-right, bottom-left.
pub fn draw_texture_corners(
	texture: &ResolvedTexture,
	corners: [[f64; 2]; 4],
	tint: Tint,
) -> Option<Quad> {
	let colour = colour_bytes(tint)?;
	Some(corner_quad(
		corners.map(|[x, y]| [x as f32, y as f32]),
		colour,
		Some(Texel::whole(&texture.region)),
	))
}

/// `DrawTextureScaledUniform(tex, x, y, scale, ...)` (D14): the offsets are scaled too, and the size is the trimmed size times the scale.
pub fn draw_texture_scaled_uniform(
	place: &ElementPlace,
	texture: &ResolvedTexture,
	x: f64,
	y: f64,
	scale: f64,
	tint: Tint,
) -> Option<Quad> {
	if !place.visible {
		return None;
	}
	let colour = colour_bytes(tint)?;
	let size = texture.size;
	let (left, top) =
		place.cut_point(x + f64::from(size.offset_x) * scale, y + f64::from(size.offset_y) * scale);
	Some(rectangle_quad(
		left as f32,
		top as f32,
		(left + cut_product(f64::from(size.width), scale)) as f32,
		(top + cut_product(f64::from(size.height), scale)) as f32,
		colour,
		Some(Texel::whole(&texture.region)),
	))
}

/// `DrawTexture_FlippedX(tex, x, y, w, h, colour)` and `DrawTexture_FlippedXIgnoreOffset` (D21): the picture mirrored left to right at the
/// position plus the element's, not cut, with no texture offset, at the size given.
pub fn draw_texture_flipped(
	place: &ElementPlace,
	texture: &ResolvedTexture,
	call: ScaledCall,
) -> Option<Quad> {
	if !place.visible {
		return None;
	}
	let colour = colour_bytes(call.tint)?;
	let (left, top) = place.exact_point(call.x, call.y);
	Some(rectangle_quad(
		left as f32,
		top as f32,
		(left + call.width) as f32,
		(top + call.height) as f32,
		colour,
		Some(Texel::whole(&texture.region).mirrored()),
	))
}

/// `DrawTextureIgnoreOffset(tex, x, y, w, h, colour)` (D21): at the cut origin and the given size, without the texture offset.
pub fn draw_texture_ignoring_offset(
	place: &ElementPlace,
	texture: &ResolvedTexture,
	call: ScaledCall,
) -> Option<Quad> {
	draw_texture_scaled(
		place,
		texture,
		ScaledCall {
			skips_off_screen: false,
			..call
		},
	)
}

/// `DrawUVSliceTexture(tex, x, y, w, h, colour, u0, v0, u1, v1)` (D21): the part of the texture between the fractions, drawn where it falls
/// when the whole texture fills the box: the origin moves by `u0 * w`, the far edge is pulled back by `(1 - u1) * w`, and the fractions are cut
/// to three decimals. The scroll is added as a whole number and the texture offsets are added.
pub fn draw_texture_slice(
	place: &ElementPlace,
	texture: &ResolvedTexture,
	call: ScaledCall,
	fractions: [f64; 4],
) -> Option<Quad> {
	if !place.visible {
		return None;
	}
	let colour = colour_bytes(call.tint)?;
	let [u0, v0, u1, v1] = fractions.map(|f| (f * SLICE_DECIMALS).trunc() / SLICE_DECIMALS);
	let size = texture.size;
	let left = call.x + f64::from(place.x) + place.scroll_x.trunc() + f64::from(size.offset_x);
	let top = call.y + f64::from(place.y) + place.scroll_y.trunc() + f64::from(size.offset_y);
	let region = &texture.region;
	let (region_width, region_height) = (f64::from(region.width), f64::from(region.height));
	let texel = Texel {
		picture: region.picture,
		left: (f64::from(region.x) + u0 * region_width) as f32,
		top: (f64::from(region.y) + v0 * region_height) as f32,
		right: (f64::from(region.x) + u1 * region_width) as f32,
		bottom: (f64::from(region.y) + v1 * region_height) as f32,
	};
	Some(rectangle_quad(
		(left + u0 * call.width) as f32,
		(top + v0 * call.height) as f32,
		(left + u1 * call.width) as f32,
		(top + v1 * call.height) as f32,
		colour,
		Some(texel),
	))
}

#[cfg(test)]
mod tests {
	use super::super::test_texture::axe;
	use super::*;

	fn bounds(quad: &Quad) -> (f32, f32, f32, f32) {
		(quad.corners[0][0], quad.corners[0][1], quad.corners[2][0], quad.corners[2][1])
	}

	/// D11 as measured: a plain draw at (10, 110) occupies columns 11 to 41 and rows 111 to 141.
	#[test]
	fn a_plain_draw_adds_the_trim_offset_and_uses_the_trimmed_size() {
		let quad =
			draw_texture(&ElementPlace::WINDOW, &axe(), 10.0, 110.0, Tint::white(1.0)).unwrap();
		assert_eq!(bounds(&quad), (11.0, 111.0, 42.0, 142.0));
		assert_eq!(quad.uvs[0], [200.0, 100.0]);
		assert_eq!(quad.uvs[2], [231.0, 131.0]);
	}

	/// D12 as measured: a stretched draw fills the box from its origin.
	#[test]
	fn a_stretched_draw_fills_the_box_without_the_offset() {
		let call = ScaledCall {
			x: 110.0,
			y: 110.0,
			width: 64.0,
			height: 64.9,
			tint: Tint::white(1.0),
			skips_off_screen: false,
		};
		let quad = draw_texture_scaled(&ElementPlace::WINDOW, &axe(), call).unwrap();
		assert_eq!(bounds(&quad), (110.0, 110.0, 174.0, 174.0));
	}

	/// D14 as measured: scale 1.5 at x = 230 gives origin 231 and size 46.
	#[test]
	fn a_uniform_scale_scales_the_offset_and_the_size() {
		let quad = draw_texture_scaled_uniform(
			&ElementPlace::WINDOW,
			&axe(),
			230.0,
			110.0,
			1.5,
			Tint::white(1.0),
		)
		.unwrap();
		assert_eq!(bounds(&quad), (231.0, 111.0, 277.0, 157.0));
	}

	/// D13: the four corners are used as given, whatever the element.
	#[test]
	fn the_corner_draw_ignores_the_element() {
		let corners = [[20.0, 20.0], [84.0, 20.0], [84.0, 84.0], [20.0, 84.0]];
		let quad = draw_texture_corners(&axe(), corners, Tint::white(1.0)).unwrap();
		assert_eq!(quad.corners[2], [84.0, 84.0]);
	}

	/// D21: the mirrored draw has no texture offset and is not cut.
	#[test]
	fn a_flipped_draw_swaps_the_texture_sides_and_keeps_fractions() {
		let call = ScaledCall {
			x: 340.5,
			y: 110.0,
			width: 31.0,
			height: 31.0,
			tint: Tint::white(1.0),
			skips_off_screen: false,
		};
		let quad = draw_texture_flipped(&ElementPlace::WINDOW, &axe(), call).unwrap();
		assert_eq!(bounds(&quad), (340.5, 110.0, 371.5, 141.0));
		assert_eq!(quad.uvs[0][0], 231.0);
		assert_eq!(quad.uvs[1][0], 200.0);
	}

	/// D21: the slice moves the origin by `u0 * w` and pulls the far edge back, the fractions are cut to three decimals.
	#[test]
	fn a_slice_is_drawn_where_it_falls_in_the_whole_box() {
		let call = ScaledCall {
			x: 100.0,
			y: 50.0,
			width: 100.0,
			height: 40.0,
			tint: Tint::white(1.0),
			skips_off_screen: false,
		};
		let quad =
			draw_texture_slice(&ElementPlace::WINDOW, &axe(), call, [0.25, 0.0, 0.5, 1.0]).unwrap();
		// The offset (1, 1) is added: left = 101; 101 + 25 = 126 to 101 + 50 = 151.
		assert_eq!(bounds(&quad), (126.0, 51.0, 151.0, 91.0));
		assert_eq!(quad.uvs[0], [207.75, 100.0]);
		assert_eq!(quad.uvs[1], [215.5, 100.0]);
	}
}
