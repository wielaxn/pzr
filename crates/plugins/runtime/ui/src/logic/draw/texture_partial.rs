//! Fill bars made of a texture: the bottom or the left part of a picture (spec/ui/drawing.md D17).

use pz_assets::ResolvedTexture;

use super::colour::colour_bytes;
use super::cut::cut;
use super::quad_builder::{Texel, rectangle_quad};
use super::skip::LOWEST_ROW;
use super::texture_fitted::{BoxCall, icon_rectangle};
use crate::types::element_place::ElementPlace;
use crate::types::quad::Quad;

/// The least a level shows in `DrawTextureIconMask`: a nearly empty level still shows 15 percent (D17).
pub const LEAST_MASK_RATIO: f64 = 0.15;

fn below_screen_or_above(
	top: i32,
	height: i32,
) -> bool {
	top + height < 0 || top > LOWEST_ROW
}

/// `DrawTextureIconMask(tex, ratio, x, y, w, h, ...)` (D17): the icon fit of D16, then only its bottom part, `ratio` raised to at least 0.15:
/// the drawn height is `cut(icon height * ratio)` at the bottom of the icon, from the lowest `cut(texture height * ratio)` rows of the image.
pub fn draw_texture_icon_mask(
	place: &ElementPlace,
	texture: &ResolvedTexture,
	ratio: f64,
	call: BoxCall,
) -> Option<Quad> {
	let (left, top, width, height) = icon_rectangle(place, texture, &call)?;
	let colour = colour_bytes(call.tint)?;
	let ratio = ratio.max(LEAST_MASK_RATIO);
	let drawn_height = cut(f64::from(height) * ratio);
	let drawn_top = top + height - drawn_height;
	if below_screen_or_above(drawn_top, drawn_height) {
		return None;
	}
	let rows = cut(f64::from(texture.size.height) * ratio);
	let texel = Texel::part(
		&texture.region,
		0.0,
		(texture.size.height - rows) as f32,
		texture.size.width as f32,
		rows as f32,
	);
	Some(rectangle_quad(
		left as f32,
		drawn_top as f32,
		(left + width) as f32,
		(drawn_top + drawn_height) as f32,
		colour,
		Some(texel),
	))
}

/// `DrawTexturePercentageBottomUp(tex, ratio, x, y, w, h, ...)` (D17): the bottom part of the image at the box size as given, with no icon
/// factor, no offsets and no minimum ratio.
pub fn draw_texture_percentage_bottom_up(
	place: &ElementPlace,
	texture: &ResolvedTexture,
	ratio: f64,
	call: BoxCall,
) -> Option<Quad> {
	if !place.visible {
		return None;
	}
	let colour = colour_bytes(call.tint)?;
	let (left, top) = place.cut_point(call.x, call.y);
	let box_height = cut(call.height);
	let drawn_height = cut(f64::from(box_height) * ratio);
	let drawn_top = top + box_height - drawn_height;
	let rows = cut(f64::from(texture.size.height) * ratio);
	let texel = Texel::part(
		&texture.region,
		0.0,
		(texture.size.height - rows) as f32,
		texture.size.width as f32,
		rows as f32,
	);
	Some(rectangle_quad(
		left as f32,
		drawn_top as f32,
		(left + cut(call.width)) as f32,
		(drawn_top + drawn_height) as f32,
		colour,
		Some(texel),
	))
}

/// `DrawTexturePercentage(tex, ratio, x, y, w, h, ...)` (D17): the left part: the drawn width is `cut(w * ratio)` and the texture columns used
/// are the leftmost `texture width * ratio`, not cut.
pub fn draw_texture_percentage(
	place: &ElementPlace,
	texture: &ResolvedTexture,
	ratio: f64,
	call: BoxCall,
) -> Option<Quad> {
	if !place.visible {
		return None;
	}
	let colour = colour_bytes(call.tint)?;
	let (left, top) = place.cut_point(call.x, call.y);
	let drawn_width = cut(call.width * ratio);
	let columns = f64::from(texture.size.width) * ratio;
	let texel = Texel::part(&texture.region, 0.0, 0.0, columns as f32, texture.size.height as f32);
	Some(rectangle_quad(
		left as f32,
		top as f32,
		(left + drawn_width) as f32,
		(top + cut(call.height)) as f32,
		colour,
		Some(texel),
	))
}

#[cfg(test)]
mod tests {
	use super::super::test_texture::axe;
	use super::*;
	use crate::types::tint::Tint;

	fn boxed() -> BoxCall {
		BoxCall {
			x: 10.0,
			y: 10.0,
			width: 62.0,
			height: 62.0,
			tint: Tint::white(1.0),
		}
	}

	#[test]
	fn a_nearly_empty_mask_still_shows_fifteen_percent_from_the_bottom() {
		let quad = draw_texture_icon_mask(&ElementPlace::WINDOW, &axe(), 0.0, boxed()).unwrap();
		// The icon fit (factor 62 / 32 = 1.9375) is 60 by 60 at (11, 11); 15 percent of 60 is 9 rows at the bottom, at 62..71.
		assert_eq!((quad.corners[0][1], quad.corners[2][1]), (62.0, 71.0));
		// cut(31 * 0.15) = 4 rows from the bottom of the image.
		assert_eq!((quad.uvs[0][1], quad.uvs[2][1]), (127.0, 131.0));
	}

	#[test]
	fn the_left_fill_uses_the_leftmost_columns() {
		let quad = draw_texture_percentage(&ElementPlace::WINDOW, &axe(), 0.5, boxed()).unwrap();
		assert_eq!((quad.corners[0][0], quad.corners[2][0]), (10.0, 41.0));
		assert_eq!((quad.uvs[0][0], quad.uvs[2][0]), (200.0, 215.5));
	}

	#[test]
	fn the_bottom_up_fill_has_no_minimum() {
		let quad =
			draw_texture_percentage_bottom_up(&ElementPlace::WINDOW, &axe(), 0.0, boxed()).unwrap();
		assert_eq!(quad.corners[0][1], quad.corners[2][1]);
	}
}
