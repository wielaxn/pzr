//! The quads of a string drawn in a font: one per glyph, in order (spec/ui/fonts-and-text.md F10 to F13, spec/ui/drawing.md D25 to D29).

use pz_assets::{FallbackChain, FallbackGlyph, Glyph, LoadedFont, ResolvedTexture};

use super::colour::colour_bytes;
use super::quad_builder::{Texel, rectangle_quad};
use super::skip::is_text_off_screen;
use super::text_measure::{LINE_FEED, measure_width};
use crate::types::element_place::ElementPlace;
use crate::types::quad::Quad;
use crate::types::tint::Tint;

/// The code of the character a code beyond the font's range is drawn as (F10).
const REPLACEMENT_CODE: u32 = 63;

/// Which end of the string the position of a text call names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextAnchor {
	/// `DrawText`: the left end.
	Left,
	/// `DrawTextCentre`: the middle, using integer division of the measured width.
	Centre,
	/// `DrawTextRight`: the right end.
	Right,
}

/// A text call: where, in what colour, and whether the skip rule applies.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextCall {
	pub x: f64,
	pub y: f64,
	pub tint: Tint,
	pub anchor: TextAnchor,
	/// Whether the text is skipped when its top is more than 100 rows above the screen or below row 4096 (D25). The centre, right and untrimmed
	/// forms have no such rule.
	pub skips_off_screen: bool,
}

/// The glyphs of a string drawn at the call's position (D25 to D29). No visibility check applies. All the lines of a centred or right-anchored
/// text start at the same left end, the one that fits the widest line (D27, D28). The origin is cut to whole pixels and each glyph is placed
/// at the origin plus the pen plus its offsets (F11).
pub fn draw_text(
	place: &ElementPlace,
	font: &LoadedFont,
	text: &str,
	call: TextCall,
) -> Vec<Quad> {
	let Some(colour) = colour_bytes(call.tint) else {
		return Vec::new();
	};
	let (origin_x, origin_y) = place.cut_point(call.x, call.y);
	if call.skips_off_screen && is_text_off_screen(origin_y) {
		return Vec::new();
	}
	let width = measure_width(font, text);
	let left = match call.anchor {
		TextAnchor::Left => origin_x,
		TextAnchor::Centre => origin_x - width / 2,
		TextAnchor::Right => origin_x - width,
	};
	glyph_quads(font, text, (f64::from(left), f64::from(origin_y)), 1.0, colour)
}

/// `DrawText(font, text, x, y, zoom, ...)` (F12): at a scale above 0 the origin is not cut; each glyph is placed at the origin plus the pen plus its
/// offsets times the zoom, at its size times the zoom; advance and kerning are multiplied by the zoom. No skip rule.
pub fn draw_text_zoomed(
	place: &ElementPlace,
	font: &LoadedFont,
	text: &str,
	call: TextCall,
	zoom: f64,
) -> Vec<Quad> {
	let Some(colour) = colour_bytes(call.tint) else {
		return Vec::new();
	};
	let (x, y) = place.exact_point(call.x, call.y);
	glyph_quads(font, text, (x, y), zoom, colour)
}

/// The quads of the glyphs of `text` from the origin, at the zoom (1 draws at the pixel).
fn glyph_quads(
	font: &LoadedFont,
	text: &str,
	origin: (f64, f64),
	zoom: f64,
	colour: [u8; 4],
) -> Vec<Quad> {
	let highest = font.font.highest_code();
	let line_height = f64::from(font.font.line_height());
	let fallback = font.fallback.as_deref();
	let japanese_first = fallback.is_some() && FallbackChain::is_japanese(text);
	let mut quads = Vec::new();
	let (mut pen_x, mut line_y) = (0.0, 0.0);
	let mut previous: Option<u32> = None;
	for unit in text.encode_utf16() {
		if unit == LINE_FEED {
			pen_x = 0.0;
			line_y += line_height * zoom;
			continue;
		}
		let beyond_the_font = u32::from(unit) > highest;
		// pzr:fix Q333 a character beyond the font's last code takes its glyph from the fallback fonts when one has it, where the original draws `?`
		let borrowed = fallback
			.filter(|_| beyond_the_font)
			.and_then(|chain| chain.glyph(u32::from(unit), japanese_first));
		if let Some(found) = borrowed {
			let place = (origin.0 + pen_x, origin.1 + line_y);
			quads.extend(fallback_glyph_quad(font, &found, place, zoom, colour));
			pen_x += f64::from(found.glyph.x_advance) * zoom;
			previous = None;
			continue;
		}
		let code = if beyond_the_font {
			REPLACEMENT_CODE
		} else {
			u32::from(unit)
		};
		let Some(glyph) = font.font.glyph(code) else {
			continue;
		};
		if let Some(before) = previous {
			pen_x += f64::from(font.font.kerning(before, code)) * zoom;
		}
		quads.extend(glyph_quad(font, glyph, (origin.0 + pen_x, origin.1 + line_y), zoom, colour));
		pen_x += f64::from(glyph.x_advance) * zoom;
		previous = Some(code);
	}
	quads
}

/// The quad of a glyph of a fallback font drawn in `font`'s text at the pen place: the line's top is moved so the fallback glyph's baseline is the
/// text font's baseline (each font's glyph offsets count from the top of its own line, and the `base` of its description file is the distance from that
/// top to its baseline). The line height of the text and the pen's step stay the text font's own, so the layout does not move; no kerning applies
/// between fonts.
fn fallback_glyph_quad(
	font: &LoadedFont,
	found: &FallbackGlyph<'_>,
	pen: (f64, f64),
	zoom: f64,
	colour: [u8; 4],
) -> Option<Quad> {
	let baseline_shift = f64::from(font.font.base_line - found.font.font.base_line) * zoom;
	glyph_quad(found.font, found.glyph, (pen.0, pen.1 + baseline_shift), zoom, colour)
}

/// The quad of one glyph: its rectangle of the page at the pen plus its offsets. The part of the rectangle outside the page's trimmed picture
/// is empty and is left off.
fn glyph_quad(
	font: &LoadedFont,
	glyph: &Glyph,
	pen: (f64, f64),
	zoom: f64,
	colour: [u8; 4],
) -> Option<Quad> {
	let page: &ResolvedTexture = font.pages.get(glyph.page)?.as_ref()?;
	let region = &page.region;
	// The glyph's rectangle in the frame of the page, cut down to what the trimmed picture holds.
	let frame_left = glyph.x - page.size.offset_x;
	let frame_top = glyph.y - page.size.offset_y;
	let left = frame_left.max(0);
	let top = frame_top.max(0);
	let right = (frame_left + glyph.width).min(region.width);
	let bottom = (frame_top + glyph.height).min(region.height);
	if right <= left || bottom <= top {
		return None;
	}
	let dest_left = pen.0 + f64::from(glyph.x_offset + (left - frame_left)) * zoom;
	let dest_top = pen.1 + f64::from(glyph.y_offset + (top - frame_top)) * zoom;
	let texel = Texel {
		picture: region.picture,
		left: (region.x + left) as f32,
		top: (region.y + top) as f32,
		right: (region.x + right) as f32,
		bottom: (region.y + bottom) as f32,
	};
	Some(rectangle_quad(
		dest_left as f32,
		dest_top as f32,
		(dest_left + f64::from(right - left) * zoom) as f32,
		(dest_top + f64::from(bottom - top) * zoom) as f32,
		colour,
		Some(texel),
	))
}

#[cfg(test)]
mod tests {
	use std::sync::Arc;

	use pz_assets::{FallbackFont, Glyph as PageGlyph, PictureId, TextureRegion, TextureSize};

	use super::super::text_measure::tests::small_font;
	use super::*;

	/// The test font on a page of its own at (10, 20) in a picture, not trimmed.
	fn font_with_page() -> LoadedFont {
		let mut font = small_font();
		font.pages.push(Some(ResolvedTexture {
			key: "pack:page".to_string(),
			size: TextureSize {
				width: 64,
				height: 64,
				frame_width: 64,
				frame_height: 64,
				offset_x: 0,
				offset_y: 0,
			},
			region: TextureRegion {
				picture: PictureId(1),
				x: 10,
				y: 20,
				width: 64,
				height: 64,
			},
		}));
		font
	}

	fn left_text(
		x: f64,
		y: f64,
	) -> TextCall {
		TextCall {
			x,
			y,
			tint: Tint::white(1.0),
			anchor: TextAnchor::Left,
			skips_off_screen: true,
		}
	}

	/// F11: the origin is cut, each glyph is at origin + pen + offsets, and the pen advances by the glyph's advance after the kerning.
	#[test]
	fn glyphs_are_placed_at_the_pen_plus_their_offsets() {
		let quads =
			draw_text(&ElementPlace::WINDOW, &font_with_page(), "ab", left_text(10.7, 20.2));
		assert_eq!(quads.len(), 2);
		// a: pen 0, y offset 2; b: pen 5 - 1 (kerning) = 4... the kerning comes before b: pen = 5 + (-1) = 4, y offset 3.
		assert_eq!(quads[0].corners[0], [10.0, 22.0]);
		assert_eq!(quads[1].corners[0], [14.0, 23.0]);
		// Each glyph is its own rectangle of the page at 1:1.
		assert_eq!(quads[0].corners[2][0] - quads[0].corners[0][0], 4.0);
		assert_eq!(quads[0].uvs[0], [10.0, 20.0]);
	}

	/// D27 and D28: the left end of a centred text is x less half the measured width, of a right text x less the width.
	#[test]
	fn centred_and_right_text_start_at_the_measured_left_end() {
		let font = font_with_page();
		let width = measure_width(&font, "ab");
		assert_eq!(width, 9);
		let centred = draw_text(
			&ElementPlace::WINDOW,
			&font,
			"ab",
			TextCall {
				anchor: TextAnchor::Centre,
				..left_text(100.0, 0.0)
			},
		);
		assert_eq!(centred[0].corners[0][0], (100 - 9 / 2) as f32);
		let right = draw_text(
			&ElementPlace::WINDOW,
			&font,
			"ab",
			TextCall {
				anchor: TextAnchor::Right,
				..left_text(100.0, 0.0)
			},
		);
		assert_eq!(right[0].corners[0][0], (100 - 9) as f32);
	}

	/// F10: a code beyond the font's highest draws as `?` when the font has one; a code inside the range without a glyph draws nothing.
	#[test]
	fn a_code_beyond_the_font_is_drawn_as_the_question_mark() {
		let mut font = font_with_page();
		let question = *font.font.glyph(u32::from('a')).expect("the glyph a");
		font.font.glyphs.insert(63, question);
		// Highest code is now 98 ('b'); U+4E2D is beyond and draws as `?`; the tab (9) is inside the range with no glyph.
		let quads = draw_text(&ElementPlace::WINDOW, &font, "\u{4e2d}\t", left_text(0.0, 0.0));
		assert_eq!(quads.len(), 1);
	}

	/// F11: a line feed starts a new line at the left end, one line height down.
	#[test]
	fn a_line_feed_starts_a_new_line() {
		let quads =
			draw_text(&ElementPlace::WINDOW, &font_with_page(), "a\na", left_text(0.0, 0.0));
		assert_eq!(quads[1].corners[0], [0.0, 11.0 + 2.0]);
	}

	/// D25: text more than 100 rows above the screen is skipped, and so is text with alpha 0.
	#[test]
	fn text_is_skipped_far_above_the_screen_and_with_alpha_zero() {
		let font = font_with_page();
		assert!(draw_text(&ElementPlace::WINDOW, &font, "a", left_text(0.0, -101.0)).is_empty());
		assert_eq!(draw_text(&ElementPlace::WINDOW, &font, "a", left_text(0.0, -100.0)).len(), 1);
		let clear = TextCall {
			tint: Tint::new(1.0, 1.0, 1.0, 0.0),
			..left_text(0.0, 0.0)
		};
		assert!(draw_text(&ElementPlace::WINDOW, &font, "a", clear).is_empty());
	}

	/// F12: scaled text is not cut, and its glyph sizes and offsets are multiplied.
	#[test]
	fn zoomed_text_keeps_the_fraction_and_scales_the_glyphs() {
		let quads = draw_text_zoomed(
			&ElementPlace::WINDOW,
			&font_with_page(),
			"a",
			left_text(10.5, 0.0),
			2.0,
		);
		assert_eq!(quads[0].corners[0], [10.5, 4.0]);
		assert_eq!(quads[0].corners[2][0] - quads[0].corners[0][0], 8.0);
	}

	/// A glyph whose rectangle lies outside the trimmed picture of its page draws nothing, and one that sticks out is cut to the picture.
	#[test]
	fn the_part_of_a_glyph_outside_the_trimmed_page_is_left_off() {
		let mut font = font_with_page();
		if let Some(Some(page)) = font.pages.get_mut(0) {
			page.region.height = 6;
		}
		let quads = draw_text(&ElementPlace::WINDOW, &font, "a", left_text(0.0, 0.0));
		// The glyph is 8 rows tall on a picture of 6 rows: 6 rows are drawn.
		assert_eq!(quads[0].corners[2][1] - quads[0].corners[0][1], 6.0);
	}

	/// A fallback font with one glyph, for U+4E2D: 6 wide and 9 tall, advance 12, 3 below its line top, on a baseline 18 below the line top.
	fn font_with_a_fallback(base_line: i32) -> LoadedFont {
		let mut other = font_with_page();
		other.font.glyphs.clear();
		other.font.glyphs.insert(
			0x4E2D,
			PageGlyph {
				x: 0,
				y: 0,
				width: 6,
				height: 9,
				x_offset: 1,
				y_offset: 3,
				x_advance: 12,
				page: 0,
			},
		);
		other.font.base_line = 18;
		let mut font = font_with_page();
		font.font.base_line = base_line;
		font.fallback = Some(Arc::new(pz_assets::FallbackChain {
			fonts: vec![Arc::new(FallbackFont::already_read(other))],
			japanese: None,
		}));
		font
	}

	/// Q333: a character beyond the font draws from the fallback font on the text font's baseline, advances the pen by the fallback glyph's advance,
	/// and measures as nothing, so a layout built from the measure is the same with and without the fallback.
	#[test]
	fn a_fallback_glyph_sits_on_the_text_fonts_baseline_and_measures_zero() {
		let font = font_with_a_fallback(14);
		let quads = draw_text(&ElementPlace::WINDOW, &font, "\u{4e2d}a", left_text(10.0, 20.0));
		assert_eq!(quads.len(), 2);
		// Baseline 14 against 18: the fallback line top is 4 higher, so the glyph is at 20 - 4 + 3 = 19, x at 10 + 1.
		assert_eq!(quads[0].corners[0], [11.0, 19.0]);
		// The pen moved by the fallback glyph's advance of 12 before `a` (offset 2 down).
		assert_eq!(quads[1].corners[0], [22.0, 22.0]);
		assert_eq!(measure_width(&font, "\u{4e2d}a"), measure_width(&font_with_page(), "a"));
		assert_eq!(measure_width(&font, "\u{4e2d}"), 0);
	}

	/// The fallback follows the zoom like every glyph: its baseline shift, offsets and advance are multiplied.
	#[test]
	fn a_zoomed_fallback_glyph_scales_its_shift_and_advance() {
		let font = font_with_a_fallback(14);
		let quads =
			draw_text_zoomed(&ElementPlace::WINDOW, &font, "\u{4e2d}a", left_text(10.0, 20.0), 2.0);
		assert_eq!(quads[0].corners[0], [12.0, 18.0]);
		assert_eq!(quads[1].corners[0], [34.0, 24.0]);
	}

	/// A character no fallback font has still draws `?`, and without a fallback chain nothing changes.
	#[test]
	fn a_character_no_font_has_stays_the_question_mark() {
		let mut font = font_with_a_fallback(14);
		let question = *font.font.glyph(u32::from('a')).expect("the glyph a");
		font.font.glyphs.insert(63, question);
		let quads = draw_text(&ElementPlace::WINDOW, &font, "\u{4e2e}", left_text(0.0, 0.0));
		assert_eq!(quads.len(), 1);
		assert_eq!(quads[0].corners[0], [0.0, 2.0]);
	}
}
