//! Reading the tags of a text object (spec/ui/fonts-and-text.md F22, F25).
//!
//! Tags are written in square brackets and matched without regard to letter case on the three letters before `=`: `[col=r,g,b]` (three whole numbers
//! of up to three characters, each 0 to 255), `[fnt=name]` (one of the valid fonts), `[img=name[,r,g,b]]`, `[cdt=minutes]` and `[br/]`. A tag
//! that opens a colour or a font is closed by `[/]`; only one such tag is open at a time, so a second opener inside the first, and a `[/]` with
//! nothing open, are text, as is anything that does not form a valid tag.

use super::settings::{MUSIC_ALIAS, MUSIC_ICON, RichTextSettings};

/// The most characters one number of a colour tag has (F22).
const MOST_COLOUR_DIGITS: usize = 3;
/// The seconds a minute of a countdown tag stands for (F22).
const SECONDS_PER_MINUTE: f64 = 60.0;
const OPEN: char = '[';
const CLOSE: char = ']';
const END_TAG: &str = "[/]";
const LINE_BREAK_TAG: &str = "[br/]";

/// What a tagged part of a text is.
#[derive(Clone, Debug, PartialEq)]
pub enum Part {
	/// Text in a font, in the colour of its tag or in none.
	Text {
		text: String,
		font: String,
		colour: Option<[u8; 3]>,
	},
	/// An image by the name of the texture, tinted or not; a chat icon is drawn at its full size, any other at three quarters.
	Image {
		name: String,
		tint: Option<[u8; 3]>,
		chat_icon: bool,
	},
	LineBreak,
}

/// What reading a string gave.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Parsed {
	pub parts: Vec<Part>,
	/// The seconds of a countdown tag, when the text had one.
	pub countdown_seconds: Option<f64>,
}

/// A tag read at a position: what it is and how many characters it takes.
enum Tag {
	Close,
	Colour([u8; 3]),
	Font(String),
	Image(String, Option<[u8; 3]>),
	Countdown(f64),
	LineBreak,
}

/// Which opener is open.
#[derive(Clone)]
enum Open {
	Colour([u8; 3]),
	Font(String),
}

/// Reads a string. `image_exists` says whether a texture of that name is known: an image tag whose texture is missing leaves no part.
pub fn parse(
	text: &str,
	settings: &RichTextSettings,
	image_exists: &dyn Fn(&str) -> bool,
) -> Parsed {
	let chars: Vec<char> = text.chars().collect();
	let mut reader = Reader {
		parts: Vec::new(),
		run: String::new(),
		open: None,
		countdown_seconds: None,
		settings,
	};
	let mut at = 0;
	while at < chars.len() {
		match tag_at(&chars[at..], settings) {
			Some((tag, length)) if reader.accepts(&tag) => {
				reader.apply(tag, image_exists);
				at += length;
			}
			_ => {
				reader.run.push(chars[at]);
				at += 1;
			}
		}
	}
	reader.flush();
	Parsed {
		parts: reader.parts,
		countdown_seconds: reader.countdown_seconds,
	}
}

struct Reader<'a> {
	parts: Vec<Part>,
	run: String,
	open: Option<Open>,
	countdown_seconds: Option<f64>,
	settings: &'a RichTextSettings,
}

impl Reader<'_> {
	/// Whether the tag does what it says here: an opener when nothing is open, a closer when something is, a colour or font only when allowed.
	fn accepts(
		&self,
		tag: &Tag,
	) -> bool {
		match tag {
			Tag::Close => self.open.is_some(),
			Tag::Colour(_) => self.settings.allow_colours && self.open.is_none(),
			Tag::Font(name) => {
				self.settings.allow_fonts
					&& self.open.is_none()
					&& self.settings.valid_fonts.iter().any(|font| font == name)
			}
			Tag::Image(..) => {
				self.settings.allow_images
					|| self.settings.allow_chat_icons
					|| self.settings.allow_any_image
			}
			Tag::Countdown(_) => true,
			Tag::LineBreak => self.settings.allow_line_breaks,
		}
	}

	fn apply(
		&mut self,
		tag: Tag,
		image_exists: &dyn Fn(&str) -> bool,
	) {
		self.flush();
		match tag {
			Tag::Close => self.open = None,
			Tag::Colour(rgb) => self.open = Some(Open::Colour(rgb)),
			Tag::Font(name) => self.open = Some(Open::Font(name)),
			Tag::Image(name, tint) => {
				if let Some(part) = image_part(&name, tint, self.settings, image_exists) {
					self.parts.push(part);
				}
			}
			Tag::Countdown(minutes) => self.countdown_seconds = Some(minutes * SECONDS_PER_MINUTE),
			Tag::LineBreak => self.parts.push(Part::LineBreak),
		}
	}

	/// Ends the run of text being collected as a part in the font and colour in force.
	fn flush(&mut self) {
		if self.run.is_empty() {
			return;
		}
		let (font, colour) = match &self.open {
			Some(Open::Font(font)) => (font.clone(), None),
			Some(Open::Colour(rgb)) => (self.settings.default_font.clone(), Some(*rgb)),
			None => (self.settings.default_font.clone(), None),
		};
		self.parts.push(Part::Text {
			text: std::mem::take(&mut self.run),
			font,
			colour,
		});
	}
}

/// F25: which texture an image tag names. A chat icon when chat icons are allowed and the name (with `music` for the music note) is in the valid
/// list; else, when images are allowed, the item picture `Item_<name>`, then `media/ui/Container_<name>`; else, when any image is allowed, the
/// name itself. None when the texture is missing.
fn image_part(
	name: &str,
	tint: Option<[u8; 3]>,
	settings: &RichTextSettings,
	image_exists: &dyn Fn(&str) -> bool,
) -> Option<Part> {
	let chat_name = if name == MUSIC_ALIAS {
		MUSIC_ICON
	} else {
		name
	};
	let found = |name: String, chat_icon: bool| {
		image_exists(&name).then_some(Part::Image {
			name,
			tint,
			chat_icon,
		})
	};
	if settings.allow_chat_icons && settings.valid_images.iter().any(|image| image == chat_name) {
		return found(chat_name.to_string(), true);
	}
	if settings.allow_images {
		let item = format!("Item_{name}");
		if image_exists(&item) {
			return found(item, false);
		}
		return found(format!("media/ui/Container_{name}"), false);
	}
	settings.allow_any_image.then(|| found(name.to_string(), false)).flatten()
}

/// The tag that starts at the first character, when bracket tags are allowed and one is there.
fn tag_at(
	chars: &[char],
	settings: &RichTextSettings,
) -> Option<(Tag, usize)> {
	if !settings.allow_bbcode || chars.first() != Some(&OPEN) {
		return None;
	}
	let upto_close = chars.iter().position(|c| *c == CLOSE)?;
	let inside: String = chars[1..upto_close].iter().collect();
	let length = upto_close + 1;
	let tag = if format!("{OPEN}{inside}{CLOSE}") == END_TAG {
		Tag::Close
	} else if format!("{OPEN}{inside}{CLOSE}").eq_ignore_ascii_case(LINE_BREAK_TAG) {
		Tag::LineBreak
	} else {
		let (name, value) = inside.split_once('=')?;
		match name.to_ascii_lowercase().as_str() {
			"col" => Tag::Colour(colour_value(value)?),
			"fnt" => Tag::Font(value.to_string()),
			"img" => image_value(value)?,
			"cdt" => Tag::Countdown(value.trim().parse().ok()?),
			_ => return None,
		}
	};
	Some((tag, length))
}

/// Three whole numbers 0 to 255, separated by commas, of at most three characters each.
fn colour_value(value: &str) -> Option<[u8; 3]> {
	let numbers: Vec<u8> = value
		.split(',')
		.map(|piece| {
			(piece.len() <= MOST_COLOUR_DIGITS && !piece.is_empty())
				.then(|| piece.parse::<u16>().ok())
				.flatten()
				.and_then(|number| u8::try_from(number).ok())
		})
		.collect::<Option<_>>()?;
	<[u8; 3]>::try_from(numbers).ok()
}

/// `name` or `name,r,g,b`.
fn image_value(value: &str) -> Option<Tag> {
	let (name, tint) = match value.split_once(',') {
		Some((name, colour)) => (name, Some(colour_value(colour)?)),
		None => (value, None),
	};
	(!name.is_empty()).then(|| Tag::Image(name.to_string(), tint))
}

#[cfg(test)]
mod tests {
	use super::*;

	fn read(text: &str) -> Parsed {
		parse(text, &RichTextSettings::default(), &|_| true)
	}

	fn unformatted(parsed: &Parsed) -> String {
		parsed
			.parts
			.iter()
			.filter_map(|part| match part {
				Part::Text {
					text,
					..
				} => Some(text.as_str()),
				_ => None,
			})
			.collect()
	}

	#[test]
	fn a_valid_colour_tag_colours_its_text_and_is_not_text() {
		let parsed = read("[col=255,0,0]red[/] plain");
		assert_eq!(unformatted(&parsed), "red plain");
		assert!(matches!(
			&parsed.parts[0],
			Part::Text {
				colour: Some([255, 0, 0]),
				..
			}
		));
	}

	#[test]
	fn a_colour_out_of_range_and_an_unknown_font_stay_text() {
		assert_eq!(
			unformatted(&read("[col=300,0,0]bad colour[/] x")),
			"[col=300,0,0]bad colour[/] x"
		);
		assert_eq!(unformatted(&read("[fnt=Bogus]x[/]")), "[fnt=Bogus]x[/]");
	}

	#[test]
	fn tag_names_ignore_letter_case_and_a_second_opener_is_text() {
		assert_eq!(unformatted(&read("[COL=1,2,3]upper tag[/]")), "upper tag");
		assert_eq!(
			unformatted(&read("[col=1,2,3][col=4,5,6]nested[/][/]")),
			"[col=4,5,6]nested[/]"
		);
	}

	#[test]
	fn a_line_break_and_a_countdown_are_consumed() {
		let parsed = read("line one[br/]line two");
		assert_eq!(parsed.parts.len(), 3);
		assert_eq!(parsed.parts[1], Part::LineBreak);
		assert_eq!(read("[cdt=2]clock").countdown_seconds, Some(120.0));
		assert_eq!(unformatted(&read("[cdt=2]clock")), "clock");
		assert!(read("[col=0,255,0]").parts.is_empty());
	}

	#[test]
	fn an_image_tag_gives_a_chat_icon_or_an_item_picture() {
		let music = read("[img=music] note");
		assert!(
			matches!(&music.parts[0], Part::Image { name, chat_icon: true, .. } if name == "Icon_music_notes")
		);
		let axe = read("[img=Axe] item");
		assert!(
			matches!(&axe.parts[0], Part::Image { name, chat_icon: false, .. } if name == "Item_Axe")
		);
		assert_eq!(unformatted(&axe), " item");
		let none = parse("[img=Zz] x", &RichTextSettings::default(), &|_| false);
		assert_eq!(none.parts.len(), 1);
	}
}
