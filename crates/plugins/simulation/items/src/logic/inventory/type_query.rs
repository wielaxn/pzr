//! A type text as the finders read it (CO7): a short type (`Hammer`), a full type (`Base.Hammer`), a list of alternatives written with `/`
//! (`Axe/Apple`), or the script type of an item (`Type:Food`).

use super::item::Item;
use super::type_text::TypeMatch;

/// The prefix that makes a text name a script type instead of an item type.
const SCRIPT_TYPE_PREFIX: &str = "Type:";

/// The mark between alternatives.
const ALTERNATIVE_MARK: char = '/';

/// One thing a type text can name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeAlternative {
	/// An item type, short or full.
	ItemType(String),
	/// The script type of the item (`Food`, `Weapon`, `AlarmClock`).
	ScriptType(String),
}

impl TypeAlternative {
	fn parse(text: &str) -> TypeAlternative {
		match text.strip_prefix(SCRIPT_TYPE_PREFIX) {
			Some(script_type) => TypeAlternative::ScriptType(script_type.to_owned()),
			None => TypeAlternative::ItemType(text.to_owned()),
		}
	}

	/// Whether the item is what this alternative names.
	pub fn names(
		&self,
		item: &Item,
	) -> bool {
		match self {
			TypeAlternative::ItemType(text) => TypeMatch::ShortOrFull.names(item, text),
			TypeAlternative::ScriptType(name) => item.class().script_type_name() == name,
		}
	}
}

/// The alternatives of a type text, in the order written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeQuery {
	alternatives: Vec<TypeAlternative>,
}

impl TypeQuery {
	/// Reads a type text: `/` separates alternatives, a `Type:` prefix names a script type.
	pub fn parse(text: &str) -> TypeQuery {
		TypeQuery {
			alternatives: text.split(ALTERNATIVE_MARK).map(TypeAlternative::parse).collect(),
		}
	}

	/// The alternatives, in the order the search tries them.
	pub fn alternatives(&self) -> &[TypeAlternative] {
		&self.alternatives
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_slash_separates_alternatives_in_the_order_written() {
		let query = TypeQuery::parse("Axe/Base.Apple");
		assert_eq!(
			query.alternatives(),
			&[
				TypeAlternative::ItemType("Axe".to_owned()),
				TypeAlternative::ItemType("Base.Apple".to_owned()),
			]
		);
	}

	#[test]
	fn a_type_prefix_names_a_script_type() {
		let query = TypeQuery::parse("Type:Food/Hammer");
		assert_eq!(
			query.alternatives(),
			&[
				TypeAlternative::ScriptType("Food".to_owned()),
				TypeAlternative::ItemType("Hammer".to_owned()),
			]
		);
	}

	#[test]
	fn a_plain_text_is_one_alternative() {
		assert_eq!(TypeQuery::parse("Apple").alternatives().len(), 1);
	}
}
