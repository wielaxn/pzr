//! Text inside a JSON string.

/// The text with quotes, backslashes and control characters escaped, without the surrounding quotes.
pub fn escape_json(text: &str) -> String {
	let mut out = String::with_capacity(text.len() + 2);
	for ch in text.chars() {
		match ch {
			'"' => out.push_str("\\\""),
			'\\' => out.push_str("\\\\"),
			'\n' => out.push_str("\\n"),
			'\r' => out.push_str("\\r"),
			'\t' => out.push_str("\\t"),
			c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
			c => out.push(c),
		}
	}
	out
}

#[cfg(test)]
mod tests {
	use super::escape_json;

	#[test]
	fn special_characters_are_escaped() {
		assert_eq!(
			escape_json("a\"b\\c\nd\te\u{1}"),
			"a\\\"b\\\\c\\nd\\te\\u0001"
		);
	}

	#[test]
	fn plain_and_non_ascii_text_is_unchanged() {
		assert_eq!(escape_json("Zombie über"), "Zombie über");
	}
}
