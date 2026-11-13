//! Matching an item against a type text (CO5, CO7): the short type (`Hammer`) or the full one (`Base.Hammer`).

use super::item::Item;

/// How many parts of the type a text may name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypeMatch {
	/// Only the short type matches: `Remove(text)` (the full type removes nothing).
	ShortOnly,
	/// The short type or the full type matches: counting, finding, `RemoveOne`, `RemoveAll`.
	ShortOrFull,
}

impl TypeMatch {
	/// Whether `text` names the item.
	pub fn names(
		self,
		item: &Item,
		text: &str,
	) -> bool {
		match self {
			TypeMatch::ShortOnly => item.type_name() == text,
			TypeMatch::ShortOrFull => item.type_name() == text || item.full_type() == text,
		}
	}
}
