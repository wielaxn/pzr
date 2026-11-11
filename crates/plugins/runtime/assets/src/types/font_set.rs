use std::collections::HashMap;
use std::sync::Arc;

use super::loaded_font::LoadedFont;

/// The font a name without a font of its own, and a missing name, stands for (spec/ui/fonts-and-text.md F1).
pub const DEFAULT_FONT: &str = "Small";
/// The fonts the list does not hold, which resolve to the default font wherever one is looked up (F1).
const FONTS_THAT_USE_THE_DEFAULT: [&str; 4] =
	["MediumNew", "AutoNormSmall", "AutoNormMedium", "AutoNormLarge"];
/// The font `DebugConsole` is: the default one (F1).
const DEBUG_CONSOLE: &str = "DebugConsole";

/// The fonts of one language at one size level, by `UIFont` name.
#[derive(Clone, Debug, Default)]
pub struct FontSet {
	pub(crate) fonts: HashMap<String, Arc<LoadedFont>>,
}

impl FontSet {
	/// The font a `UIFont` name stands for: the default font for a name the list does not hold (F1).
	pub fn font(
		&self,
		name: &str,
	) -> Option<&Arc<LoadedFont>> {
		let resolved = if name == DEBUG_CONSOLE || FONTS_THAT_USE_THE_DEFAULT.contains(&name) {
			DEFAULT_FONT
		} else {
			name
		};
		self.fonts.get(resolved).or_else(|| self.fonts.get(DEFAULT_FONT))
	}

	/// How many fonts the set holds.
	pub fn len(&self) -> usize {
		self.fonts.len()
	}

	/// Whether no font was loaded.
	pub fn is_empty(&self) -> bool {
		self.fonts.is_empty()
	}
}
