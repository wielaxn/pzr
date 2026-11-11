//! Reading a font list (`media/fonts/<LANG>/fonts.txt`): the script format, `VERSION = 1,` then one block per font. spec/ui/fonts-and-text.md F4.

use crate::types::font_entry::FontEntry;

const SUPPORTED_VERSION: &str = "1";

/// The fonts of a list, in file order. A block without a description file is skipped; a list with another version, or a block of another
/// kind, gives nothing.
pub fn parse_font_list(text: &str) -> Vec<FontEntry> {
	let mut entries = Vec::new();
	let mut current: Option<(String, Option<String>, Option<String>)> = None;
	let mut version_ok = false;
	for line in text.lines().map(str::trim) {
		if let Some(version) = line.strip_prefix("VERSION") {
			version_ok = version.trim_start_matches([' ', '=']).trim_end_matches(',').trim()
				== SUPPORTED_VERSION;
			continue;
		}
		if let Some(name) = line.strip_prefix("font ") {
			current = Some((name.trim().to_string(), None, None));
			continue;
		}
		if line == "{" || line.is_empty() {
			continue;
		}
		if line == "}" {
			if let Some((name, Some(fnt), img)) = current.take() {
				entries.push(FontEntry {
					name,
					fnt,
					img,
				});
			}
			current = None;
			continue;
		}
		if let (Some(block), Some((key, value))) = (current.as_mut(), line.split_once('=')) {
			let value = value.trim().trim_end_matches(',').trim().to_string();
			match key.trim() {
				"fnt" => block.1 = Some(value),
				"img" => block.2 = Some(value),
				_ => {}
			}
		}
	}
	if version_ok {
		entries
	} else {
		Vec::new()
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn blocks_give_fonts_with_their_files() {
		let text = "VERSION = 1,\n\nfont Code\n{\n    fnt = zomboidCode.fnt,\n    img = zomboidCode_0.png,\n}\n\nfont Odd\n{\n    fnt = odd.fnt,\n}\n\nfont Broken\n{\n    img = x.png,\n}\n";
		let fonts = parse_font_list(text);
		assert_eq!(fonts.len(), 2);
		assert_eq!(fonts[0].name, "Code");
		assert_eq!(fonts[0].fnt, "zomboidCode.fnt");
		assert_eq!(fonts[0].img.as_deref(), Some("zomboidCode_0.png"));
		assert_eq!(fonts[1].img, None);
	}

	#[test]
	fn another_version_gives_no_fonts() {
		assert!(parse_font_list("VERSION = 2,\nfont A\n{\n fnt = a.fnt,\n}\n").is_empty());
		assert!(parse_font_list("font A\n{\n fnt = a.fnt,\n}\n").is_empty());
	}
}
