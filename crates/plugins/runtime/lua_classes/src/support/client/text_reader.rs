//! A text file read line by line: the state behind a `BufferedReader` object.
//! spec/lua-vm/unicode-strings.md U30 (UTF-8, an invalid sequence becomes U+FFFD) and U31 (a line ends at a line feed, a carriage return or
//! both; the terminator is not part of the line).

/// The lines of one file and how far the Lua has read.
#[derive(Default)]
pub struct TextReader {
	lines: Vec<String>,
	next: usize,
}

impl TextReader {
	/// A reader over the bytes of a file.
	pub fn over(bytes: &[u8]) -> TextReader {
		TextReader {
			lines: split_lines(&String::from_utf8_lossy(bytes)),
			next: 0,
		}
	}

	/// The next line, or none at the end.
	pub fn next_line(&mut self) -> Option<String> {
		let line = self.lines.get(self.next).cloned()?;
		self.next += 1;
		Some(line)
	}

	/// Closes the reader: nothing more is read.
	pub fn close(&mut self) {
		self.next = self.lines.len();
	}
}

/// The lines of a text: a line ends at `\n`, `\r` or `\r\n`; text after the last terminator is a line, an empty end is not.
fn split_lines(text: &str) -> Vec<String> {
	let mut lines = Vec::new();
	let mut current = String::new();
	let mut characters = text.chars().peekable();
	while let Some(character) = characters.next() {
		match character {
			'\n' => lines.push(std::mem::take(&mut current)),
			'\r' => {
				if characters.peek() == Some(&'\n') {
					characters.next();
				}
				lines.push(std::mem::take(&mut current));
			}
			other => current.push(other),
		}
	}
	if !current.is_empty() {
		lines.push(current);
	}
	lines
}

#[cfg(test)]
mod tests {
	use super::*;

	fn all_lines(bytes: &[u8]) -> Vec<String> {
		let mut reader = TextReader::over(bytes);
		std::iter::from_fn(|| reader.next_line()).collect()
	}

	#[test]
	fn a_line_ends_at_a_line_feed_a_carriage_return_or_both() {
		assert_eq!(all_lines(b"a\nb\rc\r\nd"), ["a", "b", "c", "d"]);
		assert_eq!(all_lines(b"a\n\nb\n"), ["a", "", "b"]);
		assert_eq!(all_lines(b""), Vec::<String>::new());
	}

	#[test]
	fn an_invalid_byte_reads_as_the_replacement_character() {
		assert_eq!(all_lines(&[b'a', 233, b'b']), ["a\u{FFFD}b"]);
	}

	#[test]
	fn a_closed_reader_gives_nothing_more() {
		let mut reader = TextReader::over(b"a\nb");
		reader.close();
		assert_eq!(reader.next_line(), None);
	}
}
