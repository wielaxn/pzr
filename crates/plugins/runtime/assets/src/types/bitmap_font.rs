use std::collections::HashMap;

use super::glyph::Glyph;

/// A font read from its description file (the text form of the public BMFont format): the glyphs, the kerning amounts and the names of the
/// page images.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BitmapFont {
	/// The glyphs by character code.
	pub glyphs: HashMap<u32, Glyph>,
	/// The kerning amount of a (first, second) pair of character codes.
	pub kernings: HashMap<(u32, u32), i32>,
	/// The file names of the page images, by page number.
	pub pages: Vec<String>,
	/// The distance from the top of a line to the baseline of its glyphs, from the description file's `common` line (the `base` field of the
	/// public BMFont format). The glyphs' y offsets count from the top of the line, so this is where the baseline of the font's text lies.
	pub base_line: i32,
}

/// The code of the space, which the line height ignores (F8).
const SPACE_CODE: u32 = 32;

impl BitmapFont {
	/// The glyph of a character code.
	pub fn glyph(
		&self,
		code: u32,
	) -> Option<&Glyph> {
		self.glyphs.get(&code)
	}

	/// The amount added to the pen before `second` when `first` came before it.
	pub fn kerning(
		&self,
		first: u32,
		second: u32,
	) -> i32 {
		self.kernings.get(&(first, second)).copied().unwrap_or(0)
	}

	/// The highest character code with a glyph; a code beyond it is "outside the font" (F7, F10).
	pub fn highest_code(&self) -> u32 {
		self.glyphs.keys().copied().max().unwrap_or(0)
	}

	/// The line height: the largest `height + y offset` of any glyph except the space (F8). The header's own line height is not used.
	pub fn line_height(&self) -> i32 {
		self.glyphs
			.iter()
			.filter(|(code, _)| **code != SPACE_CODE)
			.map(|(_, glyph)| glyph.height + glyph.y_offset)
			.max()
			.unwrap_or(0)
	}
}
