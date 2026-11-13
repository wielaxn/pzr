//! Measuring a string in a font: the width of its widest line and the height of its lines (spec/ui/fonts-and-text.md F7, F8).

use pz_assets::LoadedFont;

/// The code of a line feed.
pub const LINE_FEED: u16 = 10;
/// The code of the space, which the heights leave out (F8).
const SPACE: u32 = 32;

/// The width of the string: the widest running width of its lines (F7). The string is read one UTF-16 unit at a time; a line feed sets the
/// running width back to 0; a unit with a glyph adds its advance, after the kerning of the pair (the previous glyph that had one, which a line
/// feed does not reset); **the very last unit of the string adds the glyph's drawn width instead of its advance**; a unit with no glyph, or beyond
/// the font's highest code, adds nothing.
pub fn measure_width(
	font: &LoadedFont,
	text: &str,
) -> i32 {
	let units: Vec<u16> = text.encode_utf16().collect();
	let highest = font.font.highest_code();
	let mut widest = 0;
	let mut running = 0;
	let mut previous: Option<u32> = None;
	for (position, unit) in units.iter().enumerate() {
		if *unit == LINE_FEED {
			running = 0;
			continue;
		}
		let code = u32::from(*unit);
		if code > highest {
			continue;
		}
		let Some(glyph) = font.font.glyph(code) else {
			continue;
		};
		if let Some(before) = previous {
			running += font.font.kerning(before, code);
		}
		let is_last = position + 1 == units.len();
		running += if is_last {
			glyph.width
		} else {
			glyph.x_advance
		};
		previous = Some(code);
		widest = widest.max(running);
	}
	widest
}

/// The height of the string: one line height for each line, so `(line feeds + 1) * line height`, also for the empty string (F8).
pub fn measure_height(
	font: &LoadedFont,
	text: &str,
) -> i32 {
	let lines = text.encode_utf16().filter(|unit| *unit == LINE_FEED).count() as i32 + 1;
	lines * font.font.line_height()
}

/// What a string with no glyph to draw measures as the highest drawn offset: the start of the minimum (F8).
const NO_GLYPH_OFFSET: i32 = 1_000_000;

/// The extent of the glyphs of a string below the line top (F8): the largest `height + y offset` of the glyphs of the last line, the smallest
/// `y offset` of all of them. The space, a unit with no glyph and one beyond the font's highest code are left out; a line feed restarts the
/// maximum and not the minimum.
fn glyph_extent(
	font: &LoadedFont,
	text: &str,
) -> (i32, i32) {
	let highest = font.font.highest_code();
	let (mut largest, mut smallest_offset) = (0, NO_GLYPH_OFFSET);
	for unit in text.encode_utf16() {
		if unit == LINE_FEED {
			largest = 0;
			continue;
		}
		let code = u32::from(unit);
		if code == SPACE || code > highest {
			continue;
		}
		if let Some(glyph) = font.font.glyph(code) {
			largest = largest.max(glyph.height + glyph.y_offset);
			smallest_offset = smallest_offset.min(glyph.y_offset);
		}
	}
	(largest, smallest_offset)
}

/// `MeasureStringYReal`: the tallest glyph extent minus the smallest offset (F8); a string with no glyph to draw gives 0 minus 1,000,000.
pub fn measure_height_real(
	font: &LoadedFont,
	text: &str,
) -> i32 {
	let (largest, smallest_offset) = glyph_extent(font, text);
	largest - smallest_offset
}

/// `MeasureStringYOffset`: the smallest y offset of the glyphs of the string (F8); 1,000,000 for a string with no glyph to draw.
pub fn measure_y_offset(
	font: &LoadedFont,
	text: &str,
) -> i32 {
	glyph_extent(font, text).1
}

/// `CentreStringYOffset`: the offset that centres the drawn glyphs in the string's lines: `offset - (height - real height) / 2` in integer
/// arithmetic (F8).
pub fn centre_y_offset(
	font: &LoadedFont,
	text: &str,
) -> i32 {
	let difference = measure_height(font, text) - measure_height_real(font, text);
	measure_y_offset(font, text) - difference / 2
}

#[cfg(test)]
pub(in crate::logic) mod tests {
	use pz_assets::{BitmapFont, Glyph, LoadedFont};

	use super::*;

	/// A font of three letters: `a` (advance 5, drawn 4), `b` (advance 6, drawn 5) and the space; `b` after `a` kerns by -1.
	pub(in crate::logic) fn small_font() -> LoadedFont {
		let glyph = |width, advance, y_offset| Glyph {
			x: 0,
			y: 0,
			width,
			height: 8,
			x_offset: 0,
			y_offset,
			x_advance: advance,
			page: 0,
		};
		let mut font = BitmapFont::default();
		font.glyphs.insert(u32::from('a'), glyph(4, 5, 2));
		font.glyphs.insert(u32::from('b'), glyph(5, 6, 3));
		font.glyphs.insert(32, glyph(1, 3, 20));
		font.kernings.insert((u32::from('a'), u32::from('b')), -1);
		LoadedFont {
			font,
			..LoadedFont::default()
		}
	}

	#[test]
	fn the_last_glyph_counts_its_drawn_width_and_kerning_applies_between_glyphs() {
		let font = small_font();
		// a: 5; b: kerning -1 + 6 = 5 more = 10, but b is last: -1 + 5 = 4 more = 9.
		assert_eq!(measure_width(&font, "ab"), 9);
		assert_eq!(measure_width(&font, "ba"), 6 + 4);
		assert_eq!(measure_width(&font, ""), 0);
	}

	#[test]
	fn a_line_feed_restarts_the_width_but_not_the_kerning_memory() {
		let font = small_font();
		// "a\nb": a is not last (5); after the feed the running width is 0; b is last: kerning against a (-1) + its width 5 = 4.
		assert_eq!(measure_width(&font, "a\nb"), 5);
		assert_eq!(measure_width(&font, "aaa\nb"), 15);
	}

	#[test]
	fn a_unit_without_a_glyph_or_beyond_the_font_adds_nothing() {
		let font = small_font();
		assert_eq!(measure_width(&font, "a\u{4e2d}a"), 5 + 4);
		assert_eq!(measure_width(&font, "a\tb"), 9);
	}

	#[test]
	fn a_string_with_no_glyph_measures_the_sentinels() {
		let font = small_font();
		assert_eq!(measure_height_real(&font, ""), -NO_GLYPH_OFFSET);
		assert_eq!(measure_y_offset(&font, " "), NO_GLYPH_OFFSET);
		// Small line height 11: 1,000,000 - (11 + 1,000,000) / 2.
		assert_eq!(centre_y_offset(&font, ""), NO_GLYPH_OFFSET - (11 + NO_GLYPH_OFFSET) / 2);
	}

	#[test]
	fn the_real_height_runs_from_the_smallest_offset_to_the_largest_extent_of_the_last_line() {
		let font = small_font();
		// a: extent 8 + 2 = 10, offset 2; b: extent 8 + 3 = 11, offset 3.
		assert_eq!(measure_height_real(&font, "ab"), 11 - 2);
		assert_eq!(measure_y_offset(&font, "ab"), 2);
		// The line feed restarts the maximum: only `a` (10) is on the last line, the minimum offset stays 2.
		assert_eq!(measure_height_real(&font, "b\na"), 10 - 2);
	}

	#[test]
	fn the_height_is_one_line_height_per_line() {
		let font = small_font();
		// The tallest glyph reaches 8 + 3 = 11 below its line top; the space (8 + 20) does not count.
		assert_eq!(font.font.line_height(), 11);
		assert_eq!(measure_height(&font, ""), 11);
		assert_eq!(measure_height(&font, "a\nb\n"), 33);
	}
}
