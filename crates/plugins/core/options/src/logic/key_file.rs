//! The format of the stock's key bindings file (`spec/ui/options.md` O14, `spec/ui/input.md` I30): a `VERSION=2` line, `[Section]`
//! label lines, then one `Action name=key:N[;altCode:N][;shift:true][;ctrl:true][;alt:true]` line per binding, CRLF or LF line ends.

use crate::types::stock_key_binding::StockKeyBinding;

/// The version line's key.
const VERSION_KEY: &str = "VERSION";
/// The only version this reader knows (version 1 is the old `keys.ini` format, which is not read).
pub const KEY_FILE_VERSION: u32 = 2;
const KEY_FIELD: &str = "key";
const ALT_FIELD: &str = "altCode";
const SHIFT_FIELD: &str = "shift";
const CTRL_FIELD: &str = "ctrl";
const ALT_MODIFIER_FIELD: &str = "alt";

/// What a file's text holds.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ParsedKeyFile {
	/// The bindings, in file order.
	pub bindings: Vec<StockKeyBinding>,
	/// Lines that could not be read (not the format, so left out), as written.
	pub skipped_lines: Vec<String>,
	/// Whether the version line was the one this reader knows; when it was not, `bindings` is empty.
	pub version_known: bool,
}

/// Reads the text of a bindings file. A file with another version (or none) gives no bindings: the defaults then stand. A line that is
/// not a binding is listed in `skipped_lines`; a binding that appears twice keeps its last line, as the stock's table replaces a name.
pub fn parse_key_file(text: &str) -> ParsedKeyFile {
	let mut lines =
		text.lines().map(|line| line.trim_end_matches('\r').trim()).filter(|l| !l.is_empty());
	let version_known = lines.next().is_some_and(is_known_version_line);
	let mut parsed = ParsedKeyFile {
		version_known,
		..ParsedKeyFile::default()
	};
	if !version_known {
		return parsed;
	}
	for line in lines.filter(|line| !is_section_label(line)) {
		match parse_binding_line(line) {
			Some(binding) => keep_last(&mut parsed.bindings, binding),
			None => parsed.skipped_lines.push(line.to_owned()),
		}
	}
	parsed
}

fn is_known_version_line(line: &str) -> bool {
	line.split_once('=').is_some_and(|(key, value)| {
		key.trim() == VERSION_KEY && value.trim().parse() == Ok(KEY_FILE_VERSION)
	})
}

fn is_section_label(line: &str) -> bool {
	line.starts_with('[') && line.ends_with(']')
}

fn keep_last(
	bindings: &mut Vec<StockKeyBinding>,
	binding: StockKeyBinding,
) {
	match bindings.iter_mut().find(|own| own.name == binding.name) {
		Some(own) => *own = binding,
		None => bindings.push(binding),
	}
}

fn parse_binding_line(line: &str) -> Option<StockKeyBinding> {
	let (name, fields) = line.split_once('=')?;
	let name = name.trim();
	if name.is_empty() {
		return None;
	}
	let mut binding = StockKeyBinding {
		name: name.to_owned(),
		key: 0,
		alt_key: 0,
		shift: false,
		ctrl: false,
		alt: false,
	};
	let mut has_key = false;
	for field in fields.split(';') {
		let (field_name, value) = field.split_once(':')?;
		match field_name.trim() {
			KEY_FIELD => {
				binding.key = value.trim().parse().ok()?;
				has_key = true;
			}
			ALT_FIELD => binding.alt_key = value.trim().parse().ok()?,
			SHIFT_FIELD => binding.shift = value.trim() == "true",
			CTRL_FIELD => binding.ctrl = value.trim() == "true",
			ALT_MODIFIER_FIELD => binding.alt = value.trim() == "true",
			_ => {}
		}
	}
	has_key.then_some(binding)
}

#[cfg(test)]
mod tests {
	use super::*;

	const SAMPLE: &str = "VERSION=2\r\n[Player Control]\r\nForward=key:17\r\nRun=key:42\r\n[Combat]\r\nAim=key:29;altCode:10001\r\nZoom in=key:13;shift:true;ctrl:true;alt:true\r\nReleaseRope=key:0\r\n";

	#[test]
	fn a_stock_file_gives_one_binding_per_line_in_order() {
		let parsed = parse_key_file(SAMPLE);
		assert!(parsed.version_known && parsed.skipped_lines.is_empty());
		let names: Vec<&str> = parsed.bindings.iter().map(|b| b.name.as_str()).collect();
		assert_eq!(names, ["Forward", "Run", "Aim", "Zoom in", "ReleaseRope"]);
		assert_eq!(parsed.bindings[2].alt_key, 10_001);
		assert_eq!(parsed.bindings[4].key, 0);
	}

	#[test]
	fn modifier_flags_are_read() {
		let parsed = parse_key_file(SAMPLE);
		let zoom = &parsed.bindings[3];
		assert!(zoom.shift && zoom.ctrl && zoom.alt && zoom.needs_modifier());
		assert!(!parsed.bindings[0].needs_modifier());
	}

	#[test]
	fn a_file_of_another_version_or_none_gives_no_bindings() {
		for text in
			["VERSION=1\nForward=17/0\n", "Forward=key:17\n", "", "VERSION=x\nForward=key:17\n"]
		{
			let parsed = parse_key_file(text);
			assert!(!parsed.version_known && parsed.bindings.is_empty(), "{text:?}");
		}
	}

	#[test]
	fn a_line_that_is_no_binding_is_skipped_and_listed() {
		let parsed = parse_key_file(
			"VERSION=2\nForward=key:17\nnonsense\nBad=key:x\nNoKey=altCode:3\n=key:3\n",
		);
		assert_eq!(parsed.bindings.len(), 1);
		assert_eq!(parsed.skipped_lines, ["nonsense", "Bad=key:x", "NoKey=altCode:3", "=key:3"]);
	}

	#[test]
	fn a_name_that_appears_twice_keeps_its_last_line() {
		let parsed = parse_key_file("VERSION=2\nForward=key:17\nForward=key:200\n");
		assert_eq!(parsed.bindings.len(), 1);
		assert_eq!(parsed.bindings[0].key, 200);
	}
}
