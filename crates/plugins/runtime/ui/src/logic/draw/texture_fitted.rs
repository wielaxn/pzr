//! Textures fitted into a box: kept in proportion, centred or at the corner (spec/ui/drawing.md D15, D16).

use pz_assets::ResolvedTexture;

use super::colour::colour_bytes;
use super::cut::{cut, cut_product};
use super::quad_builder::{Texel, rectangle_quad};
use crate::types::element_place::ElementPlace;
use crate::types::quad::Quad;
use crate::types::tint::Tint;

/// The box a fitted draw fills.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoxCall {
	pub x: f64,
	pub y: f64,
	pub width: f64,
	pub height: f64,
	pub tint: Tint,
}

/// Which size the scale factor of an aspect fit is taken from, and whether it is the smaller or the larger of the two ratios.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AspectFit {
	/// `DrawTextureScaledAspect`: the smaller ratio of the box to the original (untrimmed) frame.
	Inside,
	/// `DrawTextureScaledAspect2`: the smaller ratio of the box to the trimmed image.
	InsideTrimmed,
	/// `DrawTextureScaledAspect3`: the larger ratio against the original frame; the picture overflows the box in one direction.
	Cover,
}

/// The factor an aspect fit scales the picture by.
fn factor(
	fit: AspectFit,
	texture: &ResolvedTexture,
	call: &BoxCall,
) -> f64 {
	let size = texture.size;
	let (base_width, base_height) = match fit {
		AspectFit::InsideTrimmed => (size.width, size.height),
		AspectFit::Inside | AspectFit::Cover => (size.frame_width, size.frame_height),
	};
	let across = call.width / f64::from(base_width);
	let down = call.height / f64::from(base_height);
	match fit {
		AspectFit::Cover => across.max(down),
		AspectFit::Inside | AspectFit::InsideTrimmed => across.min(down),
	}
}

/// Whether the texture or the box has no positive size: the fit then draws the box as given.
fn is_degenerate(
	texture: &ResolvedTexture,
	call: &BoxCall,
) -> bool {
	let size = texture.size;
	size.width <= 0
		|| size.height <= 0
		|| size.frame_width <= 0
		|| size.frame_height <= 0
		|| call.width <= 0.0
		|| call.height <= 0.0
}

/// The quad that fills the box as given, cut (the fallback of the fits).
fn box_as_given(
	place: &ElementPlace,
	texture: &ResolvedTexture,
	call: &BoxCall,
	colour: [u8; 4],
) -> Quad {
	let (left, top) = place.cut_point(call.x, call.y);
	rectangle_quad(
		left as f32,
		top as f32,
		(left + cut(call.width)) as f32,
		(top + cut(call.height)) as f32,
		colour,
		Some(Texel::whole(&texture.region)),
	)
}

/// `DrawTextureScaledAspect`, `...Aspect2` and `...Aspect3` (D15): the trimmed image times the factor (cut), centred on the box; the position
/// is the box position less half of the difference between the drawn size and the box size, not cut separately, then cut with the scroll. The
/// offsets are not used.
pub fn draw_texture_aspect(
	place: &ElementPlace,
	texture: &ResolvedTexture,
	fit: AspectFit,
	call: BoxCall,
) -> Option<Quad> {
	if !place.visible {
		return None;
	}
	let colour = colour_bytes(call.tint)?;
	if is_degenerate(texture, &call) {
		return Some(box_as_given(place, texture, &call, colour));
	}
	let scale = factor(fit, texture, &call);
	let drawn_width = cut_product(f64::from(texture.size.width), scale);
	let drawn_height = cut_product(f64::from(texture.size.height), scale);
	let (left, top) = place.cut_point(
		call.x - (f64::from(drawn_width) - call.width) / 2.0,
		call.y - (f64::from(drawn_height) - call.height) / 2.0,
	);
	Some(rectangle_quad(
		left as f32,
		top as f32,
		(left + drawn_width) as f32,
		(top + drawn_height) as f32,
		colour,
		Some(Texel::whole(&texture.region)),
	))
}

/// `DrawTextureIcon(tex, x, y, w, h, ...)` (D16): the trimmed image at `cut(size * factor)`, at the top-left of the box plus the offsets scaled
/// by the factor and cut separately.
pub fn draw_texture_icon(
	place: &ElementPlace,
	texture: &ResolvedTexture,
	call: BoxCall,
) -> Option<Quad> {
	let (left, top, width, height) = icon_rectangle(place, texture, &call)?;
	let colour = colour_bytes(call.tint)?;
	Some(rectangle_quad(
		left as f32,
		top as f32,
		(left + width) as f32,
		(top + height) as f32,
		colour,
		Some(Texel::whole(&texture.region)),
	))
}

/// Where the icon fit puts the trimmed image: its left, top, width and height in window pixels. None for a hidden element. A texture or box
/// without a positive size gives the box as given.
pub fn icon_rectangle(
	place: &ElementPlace,
	texture: &ResolvedTexture,
	call: &BoxCall,
) -> Option<(i32, i32, i32, i32)> {
	if !place.visible {
		return None;
	}
	let (left, top) = place.cut_point(call.x, call.y);
	if is_degenerate(texture, call) {
		return Some((left, top, cut(call.width), cut(call.height)));
	}
	let size = texture.size;
	let scale = factor(AspectFit::Inside, texture, call);
	Some((
		left + cut_product(f64::from(size.offset_x), scale),
		top + cut_product(f64::from(size.offset_y), scale),
		cut_product(f64::from(size.width), scale),
		cut_product(f64::from(size.height), scale),
	))
}

#[cfg(test)]
mod tests {
	use super::super::test_texture::axe;
	use super::*;

	fn boxed(
		x: f64,
		y: f64,
		width: f64,
		height: f64,
	) -> BoxCall {
		BoxCall {
			x,
			y,
			width,
			height,
			tint: Tint::white(1.0),
		}
	}

	fn bounds(quad: &Quad) -> (f32, f32, f32, f32) {
		(quad.corners[0][0], quad.corners[0][1], quad.corners[2][0], quad.corners[2][1])
	}

	/// D15 as measured: in a 64 by 64 box at (20, 20) the 31 by 31 trimmed image is drawn 62 by 62 at (21, 21).
	#[test]
	fn an_aspect_fit_centres_the_trimmed_image_at_the_original_frames_factor() {
		let quad = draw_texture_aspect(
			&ElementPlace::WINDOW,
			&axe(),
			AspectFit::Inside,
			boxed(20.0, 20.0, 64.0, 64.0),
		)
		.unwrap();
		assert_eq!(bounds(&quad), (21.0, 21.0, 83.0, 83.0));
	}

	/// D15 as measured: in a 128 by 32 box the factor is 1 and the 31 by 31 image is at (168, 20) for a box at (120, 20).
	#[test]
	fn the_position_is_not_cut_before_it_is_centred() {
		let quad = draw_texture_aspect(
			&ElementPlace::WINDOW,
			&axe(),
			AspectFit::Inside,
			boxed(120.0, 20.0, 128.0, 32.0),
		)
		.unwrap();
		assert_eq!(bounds(&quad), (168.0, 20.0, 199.0, 51.0));
	}

	/// D15: the second form takes its factor from the trimmed size, so a 31 by 31 image fills a 62 by 62 box (the first form gives 60).
	#[test]
	fn the_second_aspect_form_takes_its_factor_from_the_trimmed_size() {
		let call = boxed(0.0, 0.0, 62.0, 62.0);
		let second =
			draw_texture_aspect(&ElementPlace::WINDOW, &axe(), AspectFit::InsideTrimmed, call)
				.unwrap();
		assert_eq!(bounds(&second), (0.0, 0.0, 62.0, 62.0));
		let first =
			draw_texture_aspect(&ElementPlace::WINDOW, &axe(), AspectFit::Inside, call).unwrap();
		assert_eq!(bounds(&first), (1.0, 1.0, 61.0, 61.0));
	}

	/// D16 as measured: the icon form in a 64 by 64 box at (420, 20) is 62 by 62 at (422, 22).
	#[test]
	fn an_icon_is_at_the_box_corner_plus_its_scaled_offset() {
		let quad = draw_texture_icon(&ElementPlace::WINDOW, &axe(), boxed(420.0, 20.0, 64.0, 64.0))
			.unwrap();
		assert_eq!(bounds(&quad), (422.0, 22.0, 484.0, 84.0));
	}

	#[test]
	fn a_box_without_size_is_drawn_as_given() {
		let quad =
			draw_texture_icon(&ElementPlace::WINDOW, &axe(), boxed(5.0, 6.0, 0.0, 10.0)).unwrap();
		assert_eq!(bounds(&quad), (5.0, 6.0, 5.0, 16.0));
	}
}
