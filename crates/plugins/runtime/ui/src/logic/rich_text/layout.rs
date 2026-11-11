//! The lines of a text object and its size (spec/ui/fonts-and-text.md F22, F23).
//!
//! A line is the sum of its parts: a text part is as wide as its string in its font (F7) and as tall as the font's line height, an image three
//! quarters of its own size cut to whole pixels, or its full size for a chat icon. The width of the object is its widest line and its height the sum
//! of the line heights, each the tallest part of the line, or the tallest line everywhere when the heights are equalised.

use std::sync::Arc;

use pz_assets::LoadedFont;

use super::parse::Part;
use super::settings::RichTextSettings;
use crate::logic::draw::text_measure::measure_width;

/// How much of its own size an image that is not a chat icon is counted at (F23).
const IMAGE_SCALE: f64 = 0.75;

/// A part with the room it takes.
#[derive(Clone, Debug, PartialEq)]
pub struct Placed {
	pub part: Part,
	pub width: i32,
	pub height: i32,
}

/// One line of the object.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Line {
	pub parts: Vec<Placed>,
	pub width: i32,
	pub height: i32,
}

/// The lines and the size of a text object.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Layout {
	pub lines: Vec<Line>,
	pub width: i32,
	pub height: i32,
}

/// What the layout asks the host for: the font of a name and the size of an image.
pub struct Sources<'a> {
	pub font: &'a dyn Fn(&str) -> Option<Arc<LoadedFont>>,
	pub image_size: &'a dyn Fn(&str) -> Option<(i32, i32)>,
}

/// Lays the parts out in lines.
pub fn layout(
	parts: &[Part],
	settings: &RichTextSettings,
	sources: &Sources<'_>,
) -> Layout {
	let mut lines = lines_of(parts, settings);
	for line in &mut lines {
		measure_line(line, settings, sources);
	}
	let tallest = lines.iter().map(|line| line.height).max().unwrap_or(0);
	if settings.equalize_line_heights {
		for line in &mut lines {
			line.height = tallest;
		}
	}
	Layout {
		width: lines.iter().map(|line| line.width).max().unwrap_or(0),
		height: lines.iter().map(|line| line.height).sum(),
		lines,
	}
}

/// The parts split into lines at the line breaks and, with a limit, when a word would pass the limit of characters in a line.
fn lines_of(
	parts: &[Part],
	settings: &RichTextSettings,
) -> Vec<Line> {
	let mut flow = Flow::new(settings.max_chars_per_line);
	for part in parts {
		match part {
			Part::LineBreak => flow.break_line(),
			Part::Text {
				text,
				font,
				colour,
			} if flow.limit > 0 => flow.add_words(text, font, *colour),
			other => flow.add(other.clone()),
		}
	}
	flow.finish()
}

/// The lines being filled and how many characters the last one holds.
struct Flow {
	limit: usize,
	lines: Vec<Line>,
	chars: usize,
	started: bool,
}

impl Flow {
	fn new(limit: usize) -> Flow {
		Flow {
			limit,
			lines: vec![Line::default()],
			chars: 0,
			started: false,
		}
	}

	fn finish(mut self) -> Vec<Line> {
		if !self.started {
			self.lines.clear();
		}
		self.lines
	}

	fn break_line(&mut self) {
		self.started = true;
		self.lines.push(Line::default());
		self.chars = 0;
	}

	fn add(
		&mut self,
		part: Part,
	) {
		self.started = true;
		self.current().parts.push(Placed {
			part,
			width: 0,
			height: 0,
		});
	}

	fn current(&mut self) -> &mut Line {
		self.lines.last_mut().expect("a line is always open")
	}

	/// A text under the per-line limit: its words are put on the line while they fit; a word that would pass the limit starts a new line, and a word
	/// longer than the limit is cut into pieces of the limit on lines of their own.
	fn add_words(
		&mut self,
		text: &str,
		font: &str,
		colour: Option<[u8; 3]>,
	) {
		for word in text.split_whitespace() {
			let mut rest: Vec<char> = word.chars().collect();
			while !rest.is_empty() {
				let room = self.room_for_word();
				if rest.len() <= room {
					self.push_text(&rest.iter().collect::<String>(), font, colour);
					rest.clear();
				} else if self.chars > 0 {
					self.break_line();
				} else {
					let piece: String = rest.drain(..room).collect();
					self.push_text(&piece, font, colour);
					self.break_line();
				}
			}
		}
	}

	/// How many characters the next word may have on this line: the limit less what the line holds and the space before the word.
	fn room_for_word(&self) -> usize {
		if self.chars == 0 {
			self.limit
		} else {
			self.limit.saturating_sub(self.chars + 1)
		}
	}

	fn push_text(
		&mut self,
		word: &str,
		font: &str,
		colour: Option<[u8; 3]>,
	) {
		self.started = true;
		let separated = if self.chars == 0 {
			word.to_string()
		} else {
			format!(" {word}")
		};
		self.chars += separated.chars().count();
		let line = self.current();
		if let Some(Placed {
			part: Part::Text {
				text,
				font: last_font,
				colour: last_colour,
			},
			..
		}) = line.parts.last_mut()
			&& last_font == font
			&& *last_colour == colour
		{
			text.push_str(&separated);
			return;
		}
		line.parts.push(Placed {
			part: Part::Text {
				text: separated,
				font: font.to_string(),
				colour,
			},
			width: 0,
			height: 0,
		});
	}
}

/// The room each part of a line takes, and the line's own width and height.
fn measure_line(
	line: &mut Line,
	settings: &RichTextSettings,
	sources: &Sources<'_>,
) {
	for placed in &mut line.parts {
		let (width, height) = part_size(&placed.part, sources);
		placed.width = width;
		placed.height = height;
	}
	line.width = line.parts.iter().map(|placed| placed.width).sum();
	line.height = line
		.parts
		.iter()
		.map(|placed| placed.height)
		.max()
		.unwrap_or_else(|| empty_line_height(settings, sources));
}

/// The height of a line with nothing in it: one line of the default font.
fn empty_line_height(
	settings: &RichTextSettings,
	sources: &Sources<'_>,
) -> i32 {
	(sources.font)(&settings.default_font).map_or(0, |font| font.font.line_height())
}

fn part_size(
	part: &Part,
	sources: &Sources<'_>,
) -> (i32, i32) {
	match part {
		Part::Text {
			text,
			font,
			..
		} => (sources.font)(font)
			.map_or((0, 0), |font| (measure_width(&font, text), font.font.line_height())),
		Part::Image {
			name,
			chat_icon,
			..
		} => (sources.image_size)(name).map_or((0, 0), |(width, height)| {
			if *chat_icon {
				(width, height)
			} else {
				(scaled(width), scaled(height))
			}
		}),
		Part::LineBreak => (0, 0),
	}
}

fn scaled(size: i32) -> i32 {
	(f64::from(size) * IMAGE_SCALE) as i32
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::logic::draw::text_measure::tests::small_font;
	use crate::logic::rich_text::parse::parse;

	/// The measuring font has `a` (advance 5, drawn 4) and `b` (6, 5) and a line height of 11.
	fn laid_out(
		text: &str,
		settings: &RichTextSettings,
	) -> Layout {
		let font = Arc::new(small_font());
		let parsed = parse(text, settings, &|_| true);
		let sources = Sources {
			font: &move |_| Some(font.clone()),
			image_size: &|_| Some((31, 31)),
		};
		layout(&parsed.parts, settings, &sources)
	}

	#[test]
	fn the_size_is_the_widest_line_by_the_sum_of_the_line_heights() {
		let settings = RichTextSettings::default();
		let one = laid_out("ab", &settings);
		assert_eq!((one.width, one.height), (9, 11));
		let two = laid_out("a[br/]ab", &settings);
		assert_eq!(two.lines.len(), 2);
		assert_eq!(two.height, 22);
	}

	#[test]
	fn an_image_counts_three_quarters_and_a_chat_icon_all() {
		let settings = RichTextSettings::default();
		assert_eq!(laid_out("[img=Axe]", &settings).height, 23);
		assert_eq!(laid_out("[img=music]", &settings).height, 31);
	}

	#[test]
	fn a_limit_breaks_lines_between_words_and_cuts_a_word_longer_than_the_limit() {
		let settings = RichTextSettings {
			max_chars_per_line: 5,
			..RichTextSettings::default()
		};
		assert_eq!(laid_out("aa bb cc", &settings).lines.len(), 2);
		let cut = laid_out(&"a".repeat(12), &settings);
		assert_eq!(cut.lines.len(), 3);
		assert!(laid_out("", &settings).lines.is_empty());
	}
}
