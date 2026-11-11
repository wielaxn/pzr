//! The fonts the interface names: the fixed heights of `MeasureFont` and the size level the automatic font size option picks for a screen height.
//! spec/ui/fonts-and-text.md F9, F16. The line height of a font is the one of its loaded file (F8), so it follows the language and the size level
//! the fonts were built at.

/// The font a nil name and a name without a font resolve to (F1).
pub const DEFAULT_FONT: &str = "Small";
/// The value of the font size option that means "automatic" (F16).
pub const AUTOMATIC_FONT_SIZE: u32 = 6;

/// The first size level an automatic size gives, and how tall a screen must be for each higher one (F16): the heights at which the level
/// rises, from level 2 up.
const AUTOMATIC_LEVEL_STARTS: [u32; 4] = [1080, 1212, 1476, 1872];

/// The size level (1 to 5) the font size option gives on a screen of the given height. An option of 1 to 5 is the level itself; the
/// automatic option (6) picks the level from the height (F16).
pub fn font_size_level(
	option: u32,
	screen_height: u32,
) -> u32 {
	if option != AUTOMATIC_FONT_SIZE {
		return option.clamp(1, 5);
	}
	let taller = AUTOMATIC_LEVEL_STARTS.iter().filter(|&&start| screen_height >= start).count();
	1 + taller as u32
}

/// The fixed height `MeasureFont` gives (F9) for the fonts that have a number of their own, which does not follow the font size option; every other
/// font gives its line height, which is the loaded font's (F8).
pub fn fixed_height(font: &str) -> Option<u32> {
	match font {
		"Small" => Some(10),
		"Dialogue" | "Medium" => Some(20),
		"Large" => Some(24),
		"Massive" | "MainMenu1" | "MainMenu2" => Some(30),
		_ => None,
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_automatic_size_rises_with_the_screen_height() {
		let level = |height| font_size_level(AUTOMATIC_FONT_SIZE, height);
		assert_eq!(
			[
				level(720),
				level(1079),
				level(1080),
				level(1211),
				level(1212),
				level(1476),
				level(1872)
			],
			[1, 1, 2, 2, 3, 4, 5]
		);
		assert_eq!(font_size_level(3, 720), 3);
	}

	#[test]
	fn a_few_fonts_have_a_fixed_height_of_their_own() {
		assert_eq!(fixed_height("Small"), Some(10));
		assert_eq!(fixed_height("Medium"), Some(20));
		assert_eq!(fixed_height("MainMenu2"), Some(30));
		assert_eq!(fixed_height("Cred1"), None);
	}
}
