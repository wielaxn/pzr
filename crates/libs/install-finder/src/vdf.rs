//! Valve's text key-value format (the language of `libraryfolders.vdf` and the app records): quoted keys with a quoted value or a
//! `{ ... }` table. Public format; read only. Keys compare without regard to case, as Steam's do.

use std::fmt;

/// One value: text or a table of entries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VdfValue {
	Text(String),
	Table(Vec<VdfEntry>),
}

/// A key and its value; a table may repeat a key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VdfEntry {
	pub key: String,
	pub value: VdfValue,
}

/// Why a file is not readable as this format.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VdfError {
	/// The text ended inside a quoted string or a table, or a key had no value.
	UnexpectedEnd,
	/// A `}` with no table open, or a `{` where a key was expected.
	UnexpectedBrace,
}

impl fmt::Display for VdfError {
	fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Self::UnexpectedEnd => write!(formatter, "the file ends in the middle of an entry"),
			Self::UnexpectedBrace => write!(formatter, "a brace is out of place"),
		}
	}
}

impl std::error::Error for VdfError {}

/// A file read as its top-level entries.
pub fn parse_vdf(text: &str) -> Result<Vec<VdfEntry>, VdfError> {
	let tokens = tokenize(text)?;
	let mut position = 0;
	let entries = read_entries(&tokens, &mut position, false)?;
	Ok(entries)
}

/// The first entry with `key`, ignoring case.
pub fn find_entry<'a>(entries: &'a [VdfEntry], key: &str) -> Option<&'a VdfEntry> {
	entries
		.iter()
		.find(|entry| entry.key.eq_ignore_ascii_case(key))
}

/// The text value of `key`, when it is text.
pub fn text_of<'a>(entries: &'a [VdfEntry], key: &str) -> Option<&'a str> {
	match &find_entry(entries, key)?.value {
		VdfValue::Text(text) => Some(text),
		VdfValue::Table(_) => None,
	}
}

/// The table value of `key`, when it is a table.
pub fn table_of<'a>(entries: &'a [VdfEntry], key: &str) -> Option<&'a [VdfEntry]> {
	match &find_entry(entries, key)?.value {
		VdfValue::Table(table) => Some(table),
		VdfValue::Text(_) => None,
	}
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Token {
	Text(String),
	Open,
	Close,
}

fn tokenize(text: &str) -> Result<Vec<Token>, VdfError> {
	let mut tokens = Vec::new();
	let mut chars = text.chars().peekable();
	while let Some(&c) = chars.peek() {
		match c {
			'{' => {
				chars.next();
				tokens.push(Token::Open);
			}
			'}' => {
				chars.next();
				tokens.push(Token::Close);
			}
			'"' => {
				chars.next();
				tokens.push(Token::Text(quoted_text(&mut chars)?));
			}
			'/' => skip_comment_or_word(&mut chars, &mut tokens),
			c if c.is_whitespace() || c == '\u{feff}' => {
				chars.next();
			}
			_ => tokens.push(Token::Text(bare_word(&mut chars))),
		}
	}
	Ok(tokens)
}

type Chars<'a> = std::iter::Peekable<std::str::Chars<'a>>;

fn quoted_text(chars: &mut Chars<'_>) -> Result<String, VdfError> {
	let mut text = String::new();
	loop {
		match chars.next().ok_or(VdfError::UnexpectedEnd)? {
			'"' => return Ok(text),
			'\\' => text.push(unescaped(chars.next().ok_or(VdfError::UnexpectedEnd)?)),
			other => text.push(other),
		}
	}
}

/// The character an escape stands for: `\\` is a backslash (Windows paths), `\"` a quote, `\n` and `\t` as usual.
fn unescaped(escaped: char) -> char {
	match escaped {
		'n' => '\n',
		't' => '\t',
		other => other,
	}
}

fn bare_word(chars: &mut Chars<'_>) -> String {
	let mut word = String::new();
	while let Some(&c) = chars.peek() {
		if c.is_whitespace() || matches!(c, '{' | '}' | '"') {
			break;
		}
		word.push(c);
		chars.next();
	}
	word
}

/// `//` starts a comment to the end of the line; a lone `/` begins a bare word.
fn skip_comment_or_word(chars: &mut Chars<'_>, tokens: &mut Vec<Token>) {
	let mut lookahead = chars.clone();
	lookahead.next();
	if lookahead.peek() == Some(&'/') {
		for c in chars.by_ref() {
			if c == '\n' {
				break;
			}
		}
	} else {
		tokens.push(Token::Text(bare_word(chars)));
	}
}

fn read_entries(
	tokens: &[Token],
	position: &mut usize,
	inside_table: bool,
) -> Result<Vec<VdfEntry>, VdfError> {
	let mut entries = Vec::new();
	loop {
		match tokens.get(*position) {
			None if inside_table => return Err(VdfError::UnexpectedEnd),
			None => return Ok(entries),
			Some(Token::Close) if inside_table => {
				*position += 1;
				return Ok(entries);
			}
			Some(Token::Close | Token::Open) => return Err(VdfError::UnexpectedBrace),
			Some(Token::Text(key)) => {
				*position += 1;
				let value = read_value(tokens, position)?;
				entries.push(VdfEntry {
					key: key.clone(),
					value,
				});
			}
		}
	}
}

fn read_value(tokens: &[Token], position: &mut usize) -> Result<VdfValue, VdfError> {
	match tokens.get(*position) {
		Some(Token::Text(text)) => {
			*position += 1;
			Ok(VdfValue::Text(text.clone()))
		}
		Some(Token::Open) => {
			*position += 1;
			Ok(VdfValue::Table(read_entries(tokens, position, true)?))
		}
		Some(Token::Close) => Err(VdfError::UnexpectedBrace),
		None => Err(VdfError::UnexpectedEnd),
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn reads_nested_tables_and_unescapes_paths() {
		let text = "\"libraryfolders\"\n{\n\t\"0\"\n\t{\n\t\t\"path\"\t\t\"D:\\\\Games\\\\Steam\"\n\t}\n}\n";
		let entries = parse_vdf(text).expect("parses");
		let folders = table_of(&entries, "LibraryFolders").expect("a table, key case ignored");
		let first = table_of(folders, "0").expect("entry 0");
		assert_eq!(text_of(first, "path"), Some("D:\\Games\\Steam"));
	}

	#[test]
	fn a_missing_close_is_an_error_and_comments_are_skipped() {
		assert_eq!(
			parse_vdf("\"a\" { \"b\" \"c\""),
			Err(VdfError::UnexpectedEnd)
		);
		assert_eq!(parse_vdf("\"a\" \"b\" }"), Err(VdfError::UnexpectedBrace));
		let entries = parse_vdf("// a comment\n\"a\" \"b\" // trailing\n").expect("parses");
		assert_eq!(text_of(&entries, "a"), Some("b"));
	}
}
