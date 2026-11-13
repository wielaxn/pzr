//! Reading a font description file: the text form of the public BMFont format, lines of `key=value` pairs after a word (`page`, `char`,
//! `kerning`) and the baseline of the `common` line. Other lines (`info`, `chars`) say nothing the interface uses. spec/ui/fonts-and-text.md "Behaviour".

use std::collections::HashMap;

use crate::types::bitmap_font::BitmapFont;
use crate::types::glyph::Glyph;

/// Reads the glyphs, kerning pairs and page file names of a description file. A line that is not understood is skipped.
pub fn parse_bitmap_font(text: &str) -> BitmapFont {
	let mut font = BitmapFont::default();
	for line in text.lines() {
		let mut words = split_words(line);
		if words.is_empty() {
			continue;
		}
		let kind = words.remove(0);
		let pairs = pairs_of(&words);
		match kind.as_str() {
			"common" => font.base_line = number(&pairs, "base").unwrap_or(0),
			"page" => add_page(&mut font, &pairs),
			"char" => add_glyph(&mut font, &pairs),
			"kerning" => add_kerning(&mut font, &pairs),
			_ => {}
		}
	}
	font
}

/// The words of a line, a double-quoted run counted as part of its word.
fn split_words(line: &str) -> Vec<String> {
	let mut words = Vec::new();
	let mut current = String::new();
	let mut quoted = false;
	for ch in line.chars() {
		match ch {
			'"' => {
				quoted = !quoted;
				current.push(ch);
			}
			c if c.is_whitespace() && !quoted => {
				if !current.is_empty() {
					words.push(std::mem::take(&mut current));
				}
			}
			c => current.push(c),
		}
	}
	if !current.is_empty() {
		words.push(current);
	}
	words
}

fn pairs_of(words: &[String]) -> HashMap<&str, &str> {
	words
		.iter()
		.filter_map(|word| word.split_once('='))
		.map(|(key, value)| (key, value.trim_matches('"')))
		.collect()
}

fn number(
	pairs: &HashMap<&str, &str>,
	key: &str,
) -> Option<i32> {
	pairs.get(key)?.parse().ok()
}

fn add_page(
	font: &mut BitmapFont,
	pairs: &HashMap<&str, &str>,
) {
	let (Some(id), Some(file)) = (number(pairs, "id"), pairs.get("file")) else {
		return;
	};
	let Ok(id) = usize::try_from(id) else {
		return;
	};
	if font.pages.len() <= id {
		font.pages.resize(id + 1, String::new());
	}
	font.pages[id] = (*file).to_string();
}

fn add_glyph(
	font: &mut BitmapFont,
	pairs: &HashMap<&str, &str>,
) {
	let field = |key| number(pairs, key);
	let (Some(id), Some(x), Some(y), Some(width), Some(height)) =
		(field("id"), field("x"), field("y"), field("width"), field("height"))
	else {
		return;
	};
	let Ok(code) = u32::try_from(id) else {
		return;
	};
	font.glyphs.insert(
		code,
		Glyph {
			x,
			y,
			width,
			height,
			x_offset: field("xoffset").unwrap_or(0),
			y_offset: field("yoffset").unwrap_or(0),
			x_advance: field("xadvance").unwrap_or(0),
			page: field("page").and_then(|p| usize::try_from(p).ok()).unwrap_or(0),
		},
	);
}

fn add_kerning(
	font: &mut BitmapFont,
	pairs: &HashMap<&str, &str>,
) {
	let (Some(first), Some(second), Some(amount)) =
		(number(pairs, "first"), number(pairs, "second"), number(pairs, "amount"))
	else {
		return;
	};
	if let (Ok(first), Ok(second)) = (u32::try_from(first), u32::try_from(second)) {
		font.kernings.insert((first, second), amount);
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	const SAMPLE: &str = "info face=\"Some Face\" size=48\n\
		common lineHeight=47 base=38 scaleW=256 scaleH=256 pages=1\n\
		page id=0 file=\"sample_0.png\"\n\
		chars count=3\n\
		char id=32 x=254 y=29 width=1 height=1 xoffset=0 yoffset=38 xadvance=12 page=0 chnl=15\n\
		char id=65 x=10 y=20 width=7 height=29 xoffset=2 yoffset=10 xadvance=11 page=0 chnl=15\n\
		char id=66 x=30 y=20 width=8 height=20 xoffset=-1 yoffset=12 xadvance=10 page=1 chnl=15\n\
		kernings count=1\n\
		kerning first=65 second=66 amount=-2\n";

	#[test]
	fn glyphs_pages_and_kerning_are_read() {
		let font = parse_bitmap_font(SAMPLE);
		assert_eq!(font.pages, vec!["sample_0.png".to_string()]);
		let a = font.glyph(65).expect("a glyph for A");
		assert_eq!((a.x, a.y, a.width, a.height), (10, 20, 7, 29));
		assert_eq!((a.x_offset, a.y_offset, a.x_advance), (2, 10, 11));
		assert_eq!(font.glyph(66).map(|g| (g.x_offset, g.page)), Some((-1, 1)));
		assert_eq!(font.kerning(65, 66), -2);
		assert_eq!(font.kerning(66, 65), 0);
		assert_eq!(font.highest_code(), 66);
		assert_eq!(font.base_line, 38);
	}

	#[test]
	fn the_line_height_is_the_tallest_glyph_below_its_offset_without_the_space() {
		let font = parse_bitmap_font(SAMPLE);
		// A: 29 + 10 = 39; B: 20 + 12 = 32; the space (1 + 38 = 39) does not count, and would not change it here.
		assert_eq!(font.line_height(), 39);
		let only_space = BitmapFont {
			glyphs: parse_bitmap_font(SAMPLE)
				.glyphs
				.into_iter()
				.filter(|(code, _)| *code == 32)
				.collect(),
			..BitmapFont::default()
		};
		assert_eq!(only_space.line_height(), 0);
	}
}
