//! The byte scanner over a DirectX text file: numbers, words and the block frame around them.
//!
//! The format separates numbers with `;` and `,` in places that depend on the data type, but the reader always knows from
//! the block kind how many numbers come next, so the scanner treats both separators like white space. Comments start with
//! `//` or `#` and run to the end of the line.

use super::block_header::BlockHeader;
use crate::ModelError;
use crate::decimal::{plain_float, plain_unsigned};
use memchr::{memchr, memchr2, memchr3};

pub(super) struct Scanner<'a> {
	bytes: &'a [u8],
	pos: usize,
}

const fn is_blank(byte: u8) -> bool {
	matches!(byte, b' ' | b'\t' | b'\r' | b'\n' | b';' | b',')
}

const fn ends_word(byte: u8) -> bool {
	is_blank(byte) || matches!(byte, b'{' | b'}' | b'"')
}

impl<'a> Scanner<'a> {
	pub(super) fn new(bytes: &'a [u8]) -> Self {
		Self { bytes, pos: 0 }
	}

	/// The byte offset of the next unread byte.
	pub(super) fn offset(&self) -> usize {
		self.pos
	}

	/// The number of bytes left; no count in the file can honestly be larger than this.
	pub(super) fn remaining(&self) -> usize {
		self.bytes.len() - self.pos
	}

	/// Moves past white space, separators and comments.
	pub(super) fn skip_blanks(&mut self) {
		loop {
			while self.pos < self.bytes.len() && is_blank(self.bytes[self.pos]) {
				self.pos += 1;
			}
			let starts_comment = match self.bytes.get(self.pos) {
				Some(b'#') => true,
				Some(b'/') => self.bytes.get(self.pos + 1) == Some(&b'/'),
				_ => false,
			};
			if !starts_comment {
				return;
			}
			self.skip_line();
		}
	}

	/// Moves to the end of the current line (the newline itself is left for the next blank skip).
	pub(super) fn skip_line(&mut self) {
		let rest = &self.bytes[self.pos..];
		self.pos += memchr(b'\n', rest).unwrap_or(rest.len());
	}

	/// The next word, or the inside of the next quoted string.
	pub(super) fn word(&mut self, what: &'static str) -> Result<&'a [u8], ModelError> {
		self.skip_blanks();
		let Some(&first) = self.bytes.get(self.pos) else {
			return Err(ModelError::UnexpectedEnd {
				what,
				offset: self.pos,
			});
		};
		if first == b'"' {
			return self.quoted(what);
		}
		let start = self.pos;
		while self.pos < self.bytes.len() && !ends_word(self.bytes[self.pos]) {
			self.pos += 1;
		}
		if start == self.pos {
			return Err(ModelError::Unexpected {
				what,
				offset: start,
			});
		}
		Ok(&self.bytes[start..self.pos])
	}

	fn quoted(&mut self, what: &'static str) -> Result<&'a [u8], ModelError> {
		let start = self.pos + 1;
		let Some(length) = memchr(b'"', &self.bytes[start..]) else {
			return Err(ModelError::UnexpectedEnd {
				what,
				offset: self.bytes.len(),
			});
		};
		self.pos = start + length + 1;
		Ok(&self.bytes[start..start + length])
	}

	/// Reads a number of the plain shape at the position with `plain`, and moves past it when a separator, a brace, a quote or the end of
	/// the file follows. Any other number is left for the general way of reading a word.
	fn take_plain<T>(&mut self, plain: fn(&[u8]) -> Option<(T, usize)>) -> Option<T> {
		let (value, length) = plain(&self.bytes[self.pos..])?;
		let ends = self
			.bytes
			.get(self.pos + length)
			.is_none_or(|&byte| ends_word(byte));
		if !ends {
			return None;
		}
		self.pos += length;
		Some(value)
	}

	/// The next number as a float.
	pub(super) fn float(&mut self, what: &'static str) -> Result<f32, ModelError> {
		let offset = self.pos;
		self.skip_blanks();
		if let Some(value) = self.take_plain(plain_float) {
			return Ok(value);
		}
		self.pos = offset;
		let word = self.word(what)?;
		parse_float(word).ok_or(ModelError::BadNumber { what, offset })
	}

	/// The next number as an unsigned integer.
	pub(super) fn unsigned(&mut self, what: &'static str) -> Result<u32, ModelError> {
		let offset = self.pos;
		self.skip_blanks();
		if let Some(value) = self.take_plain(plain_unsigned) {
			return Ok(value);
		}
		self.pos = offset;
		let word = self.word(what)?;
		parse_unsigned(word).ok_or(ModelError::BadNumber { what, offset })
	}

	/// A count that has to fit in what is left of the file (each counted item is at least one byte long).
	pub(super) fn count(&mut self, what: &'static str) -> Result<usize, ModelError> {
		let offset = self.pos;
		let count = self.unsigned(what)? as usize;
		if count > self.remaining() {
			return Err(ModelError::CountTooLarge { what, offset });
		}
		Ok(count)
	}

	/// Reads `N` floats into an array.
	pub(super) fn floats<const N: usize>(
		&mut self,
		what: &'static str,
	) -> Result<[f32; N], ModelError> {
		let mut out = [0.0; N];
		for slot in &mut out {
			*slot = self.float(what)?;
		}
		Ok(out)
	}

	/// The next block header, or the end of the enclosing block, or the end of the file.
	pub(super) fn next_header(&mut self) -> Result<BlockHeader<'a>, ModelError> {
		self.skip_blanks();
		match self.bytes.get(self.pos) {
			None => Ok(BlockHeader::End),
			Some(b'}') => {
				self.pos += 1;
				Ok(BlockHeader::Close)
			}
			Some(b'{') => self.reference(),
			Some(_) => self.block_opening(),
		}
	}

	fn reference(&mut self) -> Result<BlockHeader<'a>, ModelError> {
		self.pos += 1;
		let name = self.word("reference name")?;
		self.skip_to_close()?;
		Ok(BlockHeader::Reference { name })
	}

	fn block_opening(&mut self) -> Result<BlockHeader<'a>, ModelError> {
		let kind = self.word("block kind")?;
		let mut name: &[u8] = &[];
		loop {
			self.skip_blanks();
			match self.bytes.get(self.pos) {
				Some(b'{') => {
					self.pos += 1;
					return Ok(BlockHeader::Block { kind, name });
				}
				None => {
					return Err(ModelError::UnexpectedEnd {
						what: "block opening",
						offset: self.pos,
					});
				}
				Some(b'}') => {
					return Err(ModelError::Unexpected {
						what: "closing brace",
						offset: self.pos,
					});
				}
				Some(_) => {
					let word = self.word("block name")?;
					if name.is_empty() {
						name = word;
					}
				}
			}
		}
	}

	/// Skips the rest of a block whose opening brace is already read, including its closing brace.
	pub(super) fn skip_to_close(&mut self) -> Result<(), ModelError> {
		let mut depth = 1u32;
		loop {
			match self.next_significant_byte() {
				None => {
					return Err(ModelError::UnexpectedEnd {
						what: "closing brace",
						offset: self.pos,
					});
				}
				Some(b'{') => {
					depth += 1;
					self.pos += 1;
				}
				Some(b'}') => {
					depth -= 1;
					self.pos += 1;
					if depth == 0 {
						return Ok(());
					}
				}
				Some(b'"') => {
					self.quoted("string")?;
				}
				Some(_) => self.skip_line(),
			}
		}
	}

	/// Moves to the next brace, quote or start of a comment and answers the byte there; `None` (at the end of the file) when there is none.
	/// A `/` that does not start a comment is passed over.
	fn next_significant_byte(&mut self) -> Option<u8> {
		let rest = &self.bytes[self.pos..];
		let end = memchr3(b'{', b'}', b'"', rest).unwrap_or(rest.len());
		let mut searched = 0;
		while let Some(found) = memchr2(b'#', b'/', &rest[searched..end]) {
			let at = searched + found;
			if rest[at] == b'#' || rest.get(at + 1) == Some(&b'/') {
				self.pos += at;
				return Some(rest[at]);
			}
			searched = at + 1;
		}
		self.pos += end;
		rest.get(end).copied()
	}
}

fn parse_float(word: &[u8]) -> Option<f32> {
	std::str::from_utf8(word).ok()?.parse().ok()
}

fn parse_unsigned(word: &[u8]) -> Option<u32> {
	let mut value: u32 = 0;
	if word.is_empty() {
		return None;
	}
	for &byte in word {
		if !byte.is_ascii_digit() {
			return None;
		}
		value = value.checked_mul(10)?.checked_add(u32::from(byte - b'0'))?;
	}
	Some(value)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn numbers_ignore_the_separators_and_comments() {
		let mut scan = Scanner::new(b"  1.5;2,\n# a comment\n// another\n -3;; 7;");
		assert_eq!(scan.float("a").unwrap(), 1.5);
		assert_eq!(scan.unsigned("b").unwrap(), 2);
		assert_eq!(scan.float("c").unwrap(), -3.0);
		assert_eq!(scan.unsigned("d").unwrap(), 7);
		assert!(scan.word("e").is_err());
	}

	#[test]
	fn headers_tell_blocks_references_and_closings_apart() {
		let mut scan = Scanner::new(b"Frame Bip01 { { Name } } AnimationKey S {");
		assert_eq!(
			scan.next_header().unwrap(),
			BlockHeader::Block {
				kind: b"Frame",
				name: b"Bip01"
			}
		);
		assert_eq!(
			scan.next_header().unwrap(),
			BlockHeader::Reference { name: b"Name" }
		);
		assert_eq!(scan.next_header().unwrap(), BlockHeader::Close);
		assert_eq!(
			scan.next_header().unwrap(),
			BlockHeader::Block {
				kind: b"AnimationKey",
				name: b"S"
			}
		);
		assert_eq!(scan.next_header().unwrap(), BlockHeader::End);
	}

	#[test]
	fn skipping_a_block_honours_nesting_and_strings() {
		let mut scan = Scanner::new(b"a { \"}\" b { } } 9");
		scan.next_header().unwrap();
		scan.skip_to_close().unwrap();
		assert_eq!(scan.unsigned("n").unwrap(), 9);
	}

	#[test]
	fn skipping_a_block_ignores_braces_in_comments_and_passes_a_lone_slash() {
		let mut scan = Scanner::new(b"a { // }\n x / y # }\n z } 9");
		scan.next_header().unwrap();
		scan.skip_to_close().unwrap();
		assert_eq!(scan.unsigned("n").unwrap(), 9);
	}

	#[test]
	fn skipping_a_block_without_its_closing_brace_is_refused() {
		for text in [&b"a { b { } "[..], b"a { \"}", b"a { // }"] {
			let mut scan = Scanner::new(text);
			scan.next_header().unwrap();
			assert!(
				scan.skip_to_close().is_err(),
				"{:?}",
				String::from_utf8_lossy(text)
			);
		}
	}

	#[test]
	fn numbers_of_another_shape_than_the_plain_one_are_read_the_general_way() {
		let mut scan = Scanner::new(b"1e3; +2.5; \"0.25\"; 7.5}");
		assert_eq!(scan.float("a").unwrap(), 1000.0);
		assert_eq!(scan.float("b").unwrap(), 2.5);
		assert_eq!(scan.float("c").unwrap(), 0.25);
		assert_eq!(scan.float("d").unwrap(), 7.5);
		assert!(matches!(
			Scanner::new(b"12x;").unsigned("e"),
			Err(ModelError::BadNumber { offset: 0, .. })
		));
		assert!(Scanner::new(b"4294967296;").unsigned("f").is_err());
	}

	#[test]
	fn a_count_larger_than_the_file_is_refused() {
		let mut scan = Scanner::new(b"4000000000;");
		assert!(matches!(
			scan.count("vertices"),
			Err(ModelError::CountTooLarge { .. })
		));
	}
}
