//! The filled rectangle: the one shape the engine gives Lua for panels, borders and bars (spec/ui/drawing.md D6, D7).

use super::colour::colour_bytes;
use super::cut::cut;
use super::quad_builder::rectangle_quad;
use super::skip::is_off_screen;
use crate::types::element_place::ElementPlace;
use crate::types::quad::Quad;
use crate::types::tint::Tint;

/// What a rectangle call gives: the position and size relative to the element, and the colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RectangleCall {
	pub x: f64,
	pub y: f64,
	pub width: f64,
	pub height: f64,
	pub tint: Tint,
	/// Whether the position skip rule applies: the form with four numbers for the colour has it, the one with a colour object has none (D6).
	pub skips_off_screen: bool,
}

/// The quad of a rectangle, or none when the element is hidden, the alpha is 0 or the rectangle lies off the screen. The origin and the size are
/// cut separately, so a fractional width does not follow from the cut of the far corner; a negative size mirrors the rectangle: it covers the
/// pixels from `x + width` to `x - 1` (D6).
pub fn filled_rectangle(
	place: &ElementPlace,
	call: RectangleCall,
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
		None,
	))
}

#[cfg(test)]
mod tests {
	use super::*;

	fn call(
		x: f64,
		y: f64,
		width: f64,
		height: f64,
	) -> RectangleCall {
		RectangleCall {
			x,
			y,
			width,
			height,
			tint: Tint::new(1.0, 0.0, 0.0, 1.0),
			skips_off_screen: true,
		}
	}

	fn place_at(
		x: i32,
		y: i32,
	) -> ElementPlace {
		ElementPlace {
			x,
			y,
			..ElementPlace::WINDOW
		}
	}

	fn bounds(quad: &Quad) -> (f32, f32, f32, f32) {
		(quad.corners[0][0], quad.corners[0][1], quad.corners[2][0], quad.corners[2][1])
	}

	#[test]
	fn origin_and_size_are_cut_separately() {
		let quad = filled_rectangle(&ElementPlace::WINDOW, call(70.9, 10.9, 20.9, 10.9)).unwrap();
		assert_eq!(bounds(&quad), (70.0, 10.0, 90.0, 20.0));
	}

	#[test]
	fn the_element_position_and_scroll_are_added_before_the_cut() {
		let place = ElementPlace {
			x: 10,
			y: 400,
			scroll_x: -2.5,
			scroll_y: 0.0,
			visible: true,
		};
		let quad = filled_rectangle(&place, call(0.5, 0.5, 4.0, 4.0)).unwrap();
		// 0.5 + 10 - 2.5 = 8.0 exactly; the row is 400.5 cut to 400.
		assert_eq!(bounds(&quad), (8.0, 400.0, 12.0, 404.0));
	}

	#[test]
	fn a_negative_size_mirrors_the_rectangle() {
		let quad = filled_rectangle(&ElementPlace::WINDOW, call(130.0, 10.0, -20.0, 10.0)).unwrap();
		assert_eq!(bounds(&quad), (130.0, 10.0, 110.0, 20.0));
	}

	#[test]
	fn a_hidden_element_an_alpha_of_zero_and_an_off_screen_top_draw_nothing() {
		let hidden = ElementPlace {
			visible: false,
			..place_at(0, 0)
		};
		assert!(filled_rectangle(&hidden, call(0.0, 0.0, 5.0, 5.0)).is_none());
		let mut clear = call(0.0, 0.0, 5.0, 5.0);
		clear.tint.alpha = 0.0;
		assert!(filled_rectangle(&ElementPlace::WINDOW, clear).is_none());
		assert!(filled_rectangle(&ElementPlace::WINDOW, call(200.0, -30.0, 40.0, 20.0)).is_none());
		assert!(filled_rectangle(&ElementPlace::WINDOW, call(250.0, -5.0, 40.0, 20.0)).is_some());
		let mut unchecked = call(200.0, -30.0, 40.0, 20.0);
		unchecked.skips_off_screen = false;
		assert!(filled_rectangle(&ElementPlace::WINDOW, unchecked).is_some());
	}
}
