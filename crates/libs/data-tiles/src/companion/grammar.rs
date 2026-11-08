//! The text form of the companion tile files (spec tile-definitions.md C1): the script block grammar where an
//! entry ends at a comma or at the closing brace, and tile addresses and numbers read from the entries.

use pz_data::script::clean_script_text;

/// The deepest nesting kept (the files nest four deep); deeper blocks are matched brace for brace but dropped, which
/// keeps the tree, and dropping it, shallow on hostile input.
const MOST_NESTING_KEPT: usize = 16;

/// A block: its kind word, its `key = value` entries in order and its nested blocks in order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CompanionBlock {
	pub kind: String,
	/// A value is empty when the entry has no `=`.
	pub entries: Vec<(String, String)>,
	pub children: Vec<CompanionBlock>,
}

impl CompanionBlock {
	/// The value of the first entry with a key.
	pub fn value(&self, key: &str) -> Option<&str> {
		self.entries
			.iter()
			.find(|(k, _)| k == key)
			.map(|(_, v)| v.as_str())
	}

	/// The nested blocks of a kind, in order.
	pub fn children_of<'a>(&'a self, kind: &'a str) -> impl Iterator<Item = &'a CompanionBlock> {
		self.children.iter().filter(move |c| c.kind == kind)
	}

	/// The entries with a non-empty key, in order (text pairs).
	pub fn pairs(&self) -> Vec<(String, String)> {
		self.entries
			.iter()
			.filter(|(k, _)| !k.is_empty())
			.cloned()
			.collect()
	}

	fn add_entry(&mut self, text: &str) {
		let text = text.trim();
		if text.is_empty() {
			return;
		}
		let (key, value) = text.split_once('=').unwrap_or((text, ""));
		self.entries
			.push((key.trim().to_owned(), value.trim().to_owned()));
	}
}

/// C1: reads a companion file and returns its top-level block. Comments are removed first; an entry ends at a comma
/// or the closing brace; the kind of a block is the first word of the text before its opening brace. Blocks still
/// open at the end of the text are kept as read. Never panics; nesting is kept on the heap.
pub fn read_companion_text(text: &str) -> Option<CompanionBlock> {
	let cleaned = clean_script_text(text);
	let mut open: Vec<(CompanionBlock, String)> = vec![(CompanionBlock::default(), String::new())];
	let mut dropped_depth = 0usize;
	for character in cleaned.chars() {
		match character {
			'{' if dropped_depth > 0 || open.len() > MOST_NESTING_KEPT => dropped_depth += 1,
			'}' if dropped_depth > 0 => dropped_depth -= 1,
			_ if dropped_depth > 0 => {}
			'{' => {
				let header = open.last_mut().map(|(_, buffer)| std::mem::take(buffer));
				let kind = header
					.as_deref()
					.and_then(|h| h.split_whitespace().next())
					.unwrap_or("");
				open.push((
					CompanionBlock {
						kind: kind.to_owned(),
						..CompanionBlock::default()
					},
					String::new(),
				));
			}
			'}' => {
				if open.len() == 1 {
					break;
				}
				close_innermost(&mut open);
			}
			',' => {
				if let Some((block, buffer)) = open.last_mut() {
					block.add_entry(buffer);
					buffer.clear();
				}
			}
			other => {
				if let Some((_, buffer)) = open.last_mut() {
					buffer.push(other);
				}
			}
		}
	}
	while open.len() > 1 {
		close_innermost(&mut open);
	}
	let (mut root, buffer) = open.pop()?;
	root.add_entry(&buffer);
	root.children.into_iter().next()
}

/// Ends the innermost block: its last entry is added and it joins its parent.
fn close_innermost(open: &mut Vec<(CompanionBlock, String)>) {
	if let Some((mut block, buffer)) = open.pop() {
		block.add_entry(&buffer);
		if let Some((parent, _)) = open.last_mut() {
			parent.children.push(block);
		}
	}
}

/// How the column and row of a tile are written: `CxR` or `C R`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddressForm {
	JoinedByX,
	SeparatedByBlank,
}

/// C1, C2: a tile's column and row. `None` when the text does not hold two whole numbers.
pub fn read_address(text: &str, form: AddressForm) -> Option<(i32, i32)> {
	let mut parts: Vec<&str> = match form {
		AddressForm::JoinedByX => text.trim().split('x').collect(),
		AddressForm::SeparatedByBlank => text.split_whitespace().collect(),
	};
	parts.truncate(2);
	let [column, row] = parts[..] else {
		return None;
	};
	Some((column.trim().parse().ok()?, row.trim().parse().ok()?))
}

/// C2: how the numbers of a vector are written and scaled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumberForm {
	/// Decimal numbers joined by `x`.
	DecimalJoinedByX,
	/// Decimal numbers separated by blanks.
	DecimalSeparatedByBlank,
	/// Whole numbers joined by `x`, divided by 10000.
	TenThousandthsJoinedByX,
	/// Whole numbers separated by blanks, divided by 10000.
	TenThousandthsSeparatedByBlank,
}

/// C2: the whole-number scale of the versions that store tenths of thousandths.
const TEN_THOUSAND: f32 = 10_000.0;

impl NumberForm {
	fn separator_is_x(self) -> bool {
		matches!(
			self,
			NumberForm::DecimalJoinedByX | NumberForm::TenThousandthsJoinedByX
		)
	}

	/// One number of the text in this form.
	pub fn read_number(self, text: &str) -> Option<f32> {
		let text = text.trim();
		match self {
			NumberForm::DecimalJoinedByX | NumberForm::DecimalSeparatedByBlank => {
				text.parse::<f32>().ok().filter(|n| n.is_finite())
			}
			_ => text
				.parse::<i64>()
				.ok()
				.map(|n| (n as f64 / f64::from(TEN_THOUSAND)) as f32),
		}
	}

	/// The first `count` numbers of a vector; numbers the text lacks are 0. `None` when one that is there is not a
	/// number.
	pub fn read_vector<const N: usize>(self, text: &str) -> Option<[f32; N]> {
		let parts: Vec<&str> = if self.separator_is_x() {
			text.trim().split('x').collect()
		} else {
			text.split_whitespace().collect()
		};
		let mut vector = [0.0; N];
		for (slot, part) in vector
			.iter_mut()
			.zip(parts.iter().filter(|p| !p.is_empty()))
		{
			*slot = self.read_number(part)?;
		}
		Some(vector)
	}
}

/// The version number of a file's top block: `None` when it is missing or not a whole number.
pub fn read_version(top: &CompanionBlock) -> Option<i32> {
	top.value("VERSION")?.trim().parse().ok()
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn entries_end_at_a_comma_or_the_closing_brace_and_blocks_nest() {
		let text = "top { VERSION = 3, /* gone */ tileset { name = a, tile { xy = 0 1, k = v } } }";
		let top = read_companion_text(text).unwrap();
		assert_eq!(top.kind, "top");
		assert_eq!(top.value("VERSION"), Some("3"));
		let tile = &top.children[0].children[0];
		assert_eq!(
			(tile.kind.as_str(), tile.value("xy"), tile.value("k")),
			("tile", Some("0 1"), Some("v"))
		);
	}

	#[test]
	fn a_name_without_equals_is_a_key_with_an_empty_value() {
		let top = read_companion_text("top { list { a_1 =, b_2 =, c_3 } }").unwrap();
		let keys: Vec<_> = top.children[0]
			.pairs()
			.into_iter()
			.map(|(k, _)| k)
			.collect();
		assert_eq!(keys, ["a_1", "b_2", "c_3"]);
	}

	#[test]
	fn unfinished_and_garbage_text_gives_what_was_read_and_never_panics() {
		let top = read_companion_text("top { VERSION = 1, tileset { name = x").unwrap();
		assert_eq!(top.children[0].value("name"), Some("x"));
		assert!(read_companion_text("").is_none());
		let _ = read_companion_text("}}}{{{,,,===");
		assert!(read_companion_text("}}}").is_none());
		let deep = "a {".repeat(100_000);
		let _ = read_companion_text(&deep);
	}

	#[test]
	fn addresses_come_in_two_forms() {
		assert_eq!(read_address("3x7", AddressForm::JoinedByX), Some((3, 7)));
		assert_eq!(
			read_address(" 3 7 ", AddressForm::SeparatedByBlank),
			Some((3, 7))
		);
		assert_eq!(read_address("3 7", AddressForm::JoinedByX), None);
		assert_eq!(read_address("3x", AddressForm::JoinedByX), None);
		assert_eq!(read_address("3", AddressForm::SeparatedByBlank), None);
		assert_eq!(read_address("ax1", AddressForm::JoinedByX), None);
	}

	#[test]
	fn vectors_scale_by_form_and_missing_numbers_are_zero() {
		let tenths = NumberForm::TenThousandthsSeparatedByBlank;
		assert_eq!(
			tenths.read_vector::<3>("988 1351 848"),
			Some([0.0988, 0.1351, 0.0848])
		);
		assert_eq!(
			NumberForm::TenThousandthsJoinedByX.read_vector::<3>("-4500x0x5000"),
			Some([-0.45, 0.0, 0.5])
		);
		assert_eq!(
			NumberForm::DecimalJoinedByX.read_vector::<3>("0.5x-2"),
			Some([0.5, -2.0, 0.0])
		);
		assert_eq!(
			NumberForm::DecimalSeparatedByBlank.read_vector::<3>("1.5 2 3 4"),
			Some([1.5, 2.0, 3.0])
		);
		assert_eq!(
			tenths.read_vector::<3>("1.5 2 3"),
			None,
			"a decimal in a whole-number form"
		);
		assert_eq!(NumberForm::DecimalJoinedByX.read_vector::<3>("axb"), None);
		assert_eq!(NumberForm::DecimalJoinedByX.read_vector::<3>("inf"), None);
	}

	#[test]
	fn a_version_is_a_whole_number() {
		let top = read_companion_text("t { VERSION = 2, }").unwrap();
		assert_eq!(read_version(&top), Some(2));
		assert_eq!(
			read_version(&read_companion_text("t { VERSION = x, }").unwrap()),
			None
		);
		assert_eq!(read_version(&read_companion_text("t { }").unwrap()), None);
	}
}
