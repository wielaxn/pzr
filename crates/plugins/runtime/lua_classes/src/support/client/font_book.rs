//! The fonts of the client: the set read from the install for the language and the size level the fonts were built at (spec/ui/fonts-and-text.md
//! F2, F4, F6, F20). The set is built when the client boots; it is not rebuilt when the window is resized (F16).

use std::sync::Arc;

use pz_assets::{
	BUILTIN_FONT_NAMES, FontSet, InterfaceTextures, LoadedFont, add_fallback_glyphs,
	language_has_font_list, load_font_set, load_normal_font, register_builtin_fonts,
};

/// The point sizes of the "normal" fonts (F20).
pub const NORMAL_FONT_POINTS: std::ops::RangeInclusive<u32> = 11..=24;

/// The fonts of one client.
#[derive(Default)]
pub struct FontBook {
	set: FontSet,
	/// The normal fonts, by point size from the first of [`NORMAL_FONT_POINTS`].
	normal: Vec<Option<Arc<LoadedFont>>>,
	/// Whether the language has a font list of its own (`isUsingNonEnglishFonts`, F17).
	non_english: bool,
	/// The built-in fonts of ours, one for each of [`BUILTIN_FONT_NAMES`]; empty until [`FontBook::use_builtin`].
	builtin: Vec<Arc<LoadedFont>>,
}

impl FontBook {
	/// Reads the font set of an install for a language folder at a size level (1 to 5), with the dyslexic lists when the option asks for them.
	/// With `fallback_glyphs` the fonts get their fallback chain (Q333): a character beyond a font's range is drawn from the install's Chinese,
	/// Japanese, Korean or Thai font, and still measures nothing.
	pub fn read_install(
		install: &std::path::Path,
		textures: &Arc<InterfaceTextures>,
		language: &str,
		level: u32,
		dyslexic: bool,
		fallback_glyphs: bool,
	) -> FontBook {
		let mut set = load_font_set(install, textures, language, level, dyslexic);
		if fallback_glyphs {
			add_fallback_glyphs(&mut set, install, textures, level);
		}
		FontBook {
			set,
			normal: NORMAL_FONT_POINTS
				.map(|points| load_normal_font(install, textures, points).map(Arc::new))
				.collect(),
			non_english: language_has_font_list(install, language),
			builtin: register_builtin_fonts(textures),
		}
	}

	/// Gives the book the built-in fonts, with their pictures registered with `textures` (the table the painter loads pictures from). They need no
	/// file of the install, so they are there in a client that found none.
	pub fn use_builtin(
		&mut self,
		textures: &InterfaceTextures,
	) {
		self.builtin = register_builtin_fonts(textures);
	}

	/// The built-in font a name stands for, when the book has them.
	pub fn builtin_font(
		&self,
		name: &str,
	) -> Option<Arc<LoadedFont>> {
		let place = BUILTIN_FONT_NAMES.iter().position(|known| *known == name)?;
		self.builtin.get(place).cloned()
	}

	/// The font a `UIFont` name stands for; a name that has no font, and a missing name, give the default font.
	pub fn font(
		&self,
		name: &str,
	) -> Option<Arc<LoadedFont>> {
		// pzr:ext D902 a name of the built-in fonts (ours, not values of the stock's font enumeration) stands for a font that needs no install
		if let Some(builtin) = self.builtin_font(name) {
			return Some(builtin);
		}
		self.set.font(name).cloned()
	}

	/// The normal font of a point size, when it is one of [`NORMAL_FONT_POINTS`] and the install has its file.
	pub fn normal_font(
		&self,
		points: u32,
	) -> Option<Arc<LoadedFont>> {
		let at = points.checked_sub(*NORMAL_FONT_POINTS.start())? as usize;
		self.normal.get(at)?.clone()
	}

	/// Whether the language has a font list of its own.
	pub fn uses_non_english_fonts(&self) -> bool {
		self.non_english
	}
}
