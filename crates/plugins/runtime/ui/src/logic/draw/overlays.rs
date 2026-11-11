//! The overlays of the interface frame: the fade to black and the label of a paused game (spec/ui/render-stage.md G10, G11,
//! spec/ui/windows-and-widgets.md W3, W11).

use super::colour::colour_bytes;
use super::quad_builder::rectangle_quad;
use crate::types::pixel_rect::PixelRect;
use crate::types::quad::Quad;
use crate::types::tint::Tint;

/// The alpha of the box behind the paused label: black at 0.75 (G10).
pub const PAUSED_BOX_ALPHA: f64 = 0.75;
/// The room the paused label's box leaves around the text, in pixels (G10).
const PAUSED_BOX_PADDING: i32 = 32;
/// The paused label sits at one sixth of the screen's height (G10).
const PAUSED_ROW_DIVISOR: i32 = 6;

/// The black rectangle of a fade over `area` at the alpha the counter gives; none when the alpha is 0.
pub fn fade_rectangle(
	area: PixelRect,
	alpha: f64,
) -> Option<Quad> {
	let colour = colour_bytes(Tint::new(0.0, 0.0, 0.0, alpha))?;
	Some(rectangle_quad(
		area.x as f32,
		area.y as f32,
		(area.x + area.width) as f32,
		(area.y + area.height) as f32,
		colour,
		None,
	))
}

/// Where the paused label goes: the box behind it and the centre of its text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PausedLabel {
	pub box_area: PixelRect,
	/// The text is centred at this x and starts at this y.
	pub text_centre_x: i32,
	pub text_top: i32,
}

/// The paused label (G10): a box of the measured text width plus 32 by 1.5 line heights rounded up, centred across the screen and around
/// one sixth of the screen's height, and the text centred in it at the same row less half a line height. Divisions are integer divisions.
pub fn paused_label(
	screen: (u32, u32),
	text_width: i32,
	line_height: i32,
) -> PausedLabel {
	let (screen_width, screen_height) = (screen.0 as i32, screen.1 as i32);
	let width = text_width + PAUSED_BOX_PADDING;
	let height = (line_height * 3 + 1) / 2;
	let row = screen_height / PAUSED_ROW_DIVISOR;
	PausedLabel {
		box_area: PixelRect {
			x: screen_width / 2 - width / 2,
			y: row - height / 2,
			width,
			height,
		},
		text_centre_x: screen_width / 2,
		text_top: row - line_height / 2,
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	/// W3 as measured at 1280 by 720: a box 116 wide starting at x 582 and 24 high from row 108, for a text of 84 pixels in a font whose line
	/// height is 16.
	#[test]
	fn the_paused_box_is_where_the_oracle_measured_it() {
		let label = paused_label((1280, 720), 84, 16);
		assert_eq!(
			label.box_area,
			PixelRect {
				x: 582,
				y: 108,
				width: 116,
				height: 24
			}
		);
		assert_eq!((label.text_centre_x, label.text_top), (640, 112));
	}

	#[test]
	fn a_fade_is_a_black_rectangle_with_the_alpha_cut_to_a_byte() {
		let area = PixelRect {
			x: 0,
			y: 0,
			width: 1280,
			height: 720,
		};
		let quad = fade_rectangle(area, 0.5).unwrap();
		assert_eq!(quad.colour, [0, 0, 0, 127]);
		assert_eq!(quad.corners[2], [1280.0, 720.0]);
		assert!(fade_rectangle(area, 0.0).is_none());
	}
}
