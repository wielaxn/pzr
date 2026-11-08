//! Lua strings are sequences of UTF-16 units (spec/lua-vm/unicode-strings.md, rules U1 to U40).
//!
//! In the VM a unit takes one to three bytes: 0 to 127 one byte, 128 to 2047 two, 2048 to 65535 three (UTF-8
//! rules, extended to the surrogate units; a character beyond the Basic Multilingual Plane is a pair of units of
//! three bytes each). Rust text crosses the boundary through the functions here: [`encode_text`] makes the VM
//! bytes of a `&str`, [`decode_text`] makes text of VM bytes (a lone surrogate becomes `?`, as the game's file
//! writer and log do, rule U33), [`encode_file`] reads a file's bytes the way the game's file reader does (UTF-8
//! with U+FFFD for each malformed part, rule U30) and [`decode_file`] writes them back.

/// The replacement for a malformed part of UTF-8 input.
const REPLACEMENT: char = '\u{FFFD}';
/// What a lone surrogate unit is written as.
const LONE_SURROGATE_TEXT: char = '?';

const HIGH_SURROGATES: std::ops::Range<u32> = 0xD800..0xDC00;
const LOW_SURROGATES: std::ops::Range<u32> = 0xDC00..0xE000;

/// The VM bytes of one unit.
fn push_unit(out: &mut Vec<u8>, unit: u32) {
	if unit < 0x80 {
		out.push(unit as u8);
	} else if unit < 0x800 {
		out.push(0xC0 | (unit >> 6) as u8);
		out.push(0x80 | (unit & 0x3F) as u8);
	} else {
		out.push(0xE0 | (unit >> 12) as u8);
		out.push(0x80 | ((unit >> 6) & 0x3F) as u8);
		out.push(0x80 | (unit & 0x3F) as u8);
	}
}

/// The VM bytes of text.
pub fn encode_text(text: &str) -> Vec<u8> {
	if text.is_ascii() {
		return text.as_bytes().to_vec();
	}
	let mut out = Vec::with_capacity(text.len() + text.len() / 2);
	for c in text.chars() {
		let code = c as u32;
		if code >= 0x10000 {
			let offset = code - 0x10000;
			push_unit(&mut out, 0xD800 + (offset >> 10));
			push_unit(&mut out, 0xDC00 + (offset & 0x3FF));
		} else {
			push_unit(&mut out, code);
		}
	}
	out
}

/// The units of VM bytes. Bytes that do not form a unit are U+FFFD, one unit per byte.
fn units_of(bytes: &[u8]) -> Vec<u32> {
	let mut units = Vec::with_capacity(bytes.len());
	let mut i = 0;
	while i < bytes.len() {
		let b = u32::from(bytes[i]);
		let cont = |k: usize| bytes.get(i + k).is_some_and(|c| c & 0xC0 == 0x80);
		let (unit, used) = if b < 0x80 {
			(b, 1)
		} else if (0xC2..0xE0).contains(&b) && cont(1) {
			(((b & 0x1F) << 6) | (u32::from(bytes[i + 1]) & 0x3F), 2)
		} else if (0xE0..0xF0).contains(&b) && cont(1) && cont(2) {
			(
				((b & 0x0F) << 12)
					| ((u32::from(bytes[i + 1]) & 0x3F) << 6)
					| (u32::from(bytes[i + 2]) & 0x3F),
				3,
			)
		} else {
			(u32::from(REPLACEMENT), 1)
		};
		units.push(unit);
		i += used;
	}
	units
}

/// Text of VM bytes: a pair of surrogate units is one character, a lone surrogate unit is `?`.
pub fn decode_text(bytes: &[u8]) -> String {
	if bytes.is_ascii() {
		return String::from_utf8_lossy(bytes).into_owned();
	}
	let units = units_of(bytes);
	let mut text = String::with_capacity(units.len());
	let mut i = 0;
	while i < units.len() {
		let unit = units[i];
		if HIGH_SURROGATES.contains(&unit)
			&& units.get(i + 1).is_some_and(|u| LOW_SURROGATES.contains(u))
		{
			let code = 0x10000 + ((unit - 0xD800) << 10) + (units[i + 1] - 0xDC00);
			text.push(char::from_u32(code).unwrap_or(REPLACEMENT));
			i += 2;
		} else if HIGH_SURROGATES.contains(&unit) || LOW_SURROGATES.contains(&unit) {
			text.push(LONE_SURROGATE_TEXT);
			i += 1;
		} else {
			text.push(char::from_u32(unit).unwrap_or(REPLACEMENT));
			i += 1;
		}
	}
	text
}

/// The VM bytes of a file's content: it is read as UTF-8 and each malformed part is U+FFFD (rule U30). A byte
/// order mark stays a character, so a Lua file that starts with one does not load (rule U26).
pub fn encode_file(file_bytes: &[u8]) -> Vec<u8> {
	encode_text(&String::from_utf8_lossy(file_bytes))
}

/// The bytes a file gets from VM bytes: UTF-8, a lone surrogate unit written as `?` (rule U33).
pub fn decode_file(bytes: &[u8]) -> Vec<u8> {
	decode_text(bytes).into_bytes()
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn ascii_is_unchanged() {
		assert_eq!(encode_text("abc"), b"abc");
		assert_eq!(decode_text(b"abc"), "abc");
	}

	#[test]
	fn a_character_beyond_the_plane_is_two_units_of_three_bytes() {
		let bytes = encode_text("\u{1F600}");
		assert_eq!(bytes, [0xED, 0xA0, 0xBD, 0xED, 0xB8, 0x80]);
		assert_eq!(decode_text(&bytes), "\u{1F600}");
	}

	#[test]
	fn two_byte_and_three_byte_characters_keep_their_utf8_form() {
		assert_eq!(encode_text("é€"), "é€".as_bytes());
		assert_eq!(decode_text("é€".as_bytes()), "é€");
	}

	#[test]
	fn a_lone_surrogate_is_written_as_a_question_mark() {
		assert_eq!(decode_text(&[b'a', 0xED, 0xA0, 0xBD, b'b']), "a?b");
		assert_eq!(decode_text(&[0xED, 0xB8, 0x80]), "?");
		assert_eq!(decode_file(&[0xED, 0xA0, 0xBD]), b"?");
	}

	#[test]
	fn a_file_with_malformed_bytes_gets_the_replacement_character() {
		assert_eq!(decode_text(&encode_file(&[0x61, 0xE9, 0x62])), "a\u{FFFD}b");
		assert_eq!(decode_text(&encode_file(&[0xE2, 0x82])), "\u{FFFD}");
	}

	#[test]
	fn a_byte_order_mark_stays_a_character() {
		let bytes = encode_file(&[0xEF, 0xBB, 0xBF, b'x']);
		assert_eq!(bytes, [0xEF, 0xBB, 0xBF, b'x']);
	}

	#[test]
	fn damaged_bytes_still_decode() {
		assert_eq!(decode_text(&[0x80, 0xE2, 0x82]), "\u{FFFD}\u{FFFD}\u{FFFD}");
	}
}
