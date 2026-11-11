//! What a text object reads and how (spec/ui/fonts-and-text.md F22).

/// The font a text object starts with (F22).
pub const START_FONT: &str = "Dialogue";
/// The fonts a `[fnt=...]` tag may name (F22).
pub const START_VALID_FONTS: [&str; 6] =
	["Small", "Dialogue", "Medium", "Code", "Large", "Massive"];
/// The images a text object takes as chat icons, by the name the tag gives (F25).
pub const START_VALID_IMAGES: [&str; 4] =
	["Icon_music_notes", "media/ui/CarKey.png", "media/ui/ArrowUp.png", "media/ui/ArrowDown.png"];
/// The name `music` stands for in an image tag (F25).
pub const MUSIC_ALIAS: &str = "music";
pub const MUSIC_ICON: &str = "Icon_music_notes";

/// The outline colour a text object starts with: opaque black.
const START_OUTLINE: [u8; 4] = [0, 0, 0, 255];

/// How a text is aligned against the position it is drawn at (F24).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Alignment {
	Left,
	Centre,
	Right,
}

/// The switches and defaults of one text object.
#[derive(Clone, Debug, PartialEq)]
pub struct RichTextSettings {
	/// The colour of text no tag colours, red, green and blue in 0 to 255 (F22).
	pub default_colour: [u8; 3],
	pub default_font: String,
	pub alignment: Alignment,
	/// The most characters on a line; 0 for no limit (F22).
	pub max_chars_per_line: usize,
	/// The colour of the outline copies of a text, red, green, blue and alpha in 0 to 255; a draw that asks for the outline uses it (F24).
	pub outline: [u8; 4],
	pub allow_bbcode: bool,
	pub allow_images: bool,
	pub allow_chat_icons: bool,
	pub allow_any_image: bool,
	pub allow_colours: bool,
	pub allow_fonts: bool,
	pub allow_line_breaks: bool,
	/// Whether every line is as tall as the tallest one (F23).
	pub equalize_line_heights: bool,
	pub valid_fonts: Vec<String>,
	pub valid_images: Vec<String>,
}

impl Default for RichTextSettings {
	fn default() -> Self {
		RichTextSettings {
			default_colour: [255; 3],
			default_font: START_FONT.to_string(),
			alignment: Alignment::Centre,
			max_chars_per_line: 0,
			outline: START_OUTLINE,
			allow_bbcode: true,
			allow_images: true,
			allow_chat_icons: true,
			allow_any_image: false,
			allow_colours: true,
			allow_fonts: true,
			allow_line_breaks: true,
			equalize_line_heights: false,
			valid_fonts: START_VALID_FONTS.iter().map(|font| font.to_string()).collect(),
			valid_images: START_VALID_IMAGES.iter().map(|image| image.to_string()).collect(),
		}
	}
}
