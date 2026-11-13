use std::sync::Arc;

use super::fallback_font::FallbackFont;
use super::glyph::Glyph;
use super::loaded_font::LoadedFont;

/// The first code of the kana blocks (hiragana and katakana).
const KANA_FIRST: u16 = 0x3040;
/// The last code of the kana blocks.
const KANA_LAST: u16 = 0x30FF;

/// A glyph a fallback chain found, with the font whose page it is on.
#[derive(Clone, Copy, Debug)]
pub struct FallbackGlyph<'a> {
	pub font: &'a LoadedFont,
	pub glyph: &'a Glyph,
}

/// The fonts a text falls back to for a character the font it is drawn in has no glyph for (registry Q333): the first font of the chain that
/// has the glyph supplies it. The order is the one the install's data supports: the Han characters are in the Chinese and the Japanese
/// fonts (the Chinese one has the wider set, and the Chinese language has two entries of the credits where the Japanese has one), the kana
/// only in the Japanese font, the Hangul only in the Korean font and the Thai letters only in the Thai font, so every other order of the
/// last two gives the same picture. A text that holds a kana is Japanese, so the Japanese font goes first for it.
#[derive(Debug, Default)]
pub struct FallbackChain {
	/// The fonts in the order for a text with no kana.
	pub fonts: Vec<Arc<FallbackFont>>,
	/// The Japanese font, tried first for a text with a kana.
	pub japanese: Option<Arc<FallbackFont>>,
}

impl FallbackChain {
	/// Whether the chain has no font at all.
	pub fn is_empty(&self) -> bool {
		self.fonts.is_empty()
	}

	/// Whether a text is Japanese: it holds a kana, which only the Japanese font of the install has.
	pub fn is_japanese(text: &str) -> bool {
		text.encode_utf16().any(|unit| (KANA_FIRST..=KANA_LAST).contains(&unit))
	}

	/// The glyph of a character code from the first font that has it, the Japanese one first when `japanese_first` is set.
	pub fn glyph(
		&self,
		code: u32,
		japanese_first: bool,
	) -> Option<FallbackGlyph<'_>> {
		let preferred = self.japanese.iter().filter(|_| japanese_first);
		preferred.chain(&self.fonts).find_map(|fallback| {
			let font = fallback.font();
			font.font.glyph(code).map(|glyph| FallbackGlyph {
				font,
				glyph,
			})
		})
	}
}
