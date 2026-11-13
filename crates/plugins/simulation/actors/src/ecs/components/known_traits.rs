//! Every trait a character has, by registered identifier (`base:handy`), in the order they were given.

use crate::logic::traits::{Trait, TraitSet};

/// The traits of a character as the Lua sees them: all of the game's traits, not only the ones the rules read ([`TraitSet`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KnownTraits {
	identifiers: Vec<String>,
}

impl KnownTraits {
	/// A character with no traits.
	pub fn new() -> Self {
		Self::default()
	}

	/// The traits with these identifiers, in order; a repeated identifier counts once.
	pub fn from_identifiers<S: AsRef<str>>(identifiers: &[S]) -> Self {
		let mut known = Self::new();
		identifiers.iter().for_each(|identifier| {
			known.add(identifier.as_ref());
		});
		known
	}

	/// Gives the character the trait; false when it had it already.
	pub fn add(
		&mut self,
		identifier: &str,
	) -> bool {
		if self.has(identifier) {
			return false;
		}
		self.identifiers.push(identifier.to_owned());
		true
	}

	/// Takes the trait away; false when the character did not have it.
	pub fn remove(
		&mut self,
		identifier: &str,
	) -> bool {
		let before = self.identifiers.len();
		self.identifiers.retain(|held| held != identifier);
		self.identifiers.len() != before
	}

	/// Whether the character has the trait.
	pub fn has(
		&self,
		identifier: &str,
	) -> bool {
		self.identifiers.iter().any(|held| held == identifier)
	}

	/// The identifiers in the order the traits were given.
	pub fn identifiers(&self) -> &[String] {
		&self.identifiers
	}

	/// The traits the rules read, as the set the body and skill rules take.
	pub fn rule_traits(&self) -> TraitSet {
		let mut set = TraitSet::new();
		self.identifiers
			.iter()
			.filter_map(|id| Trait::from_identifier(id))
			.for_each(|t| set.add(t));
		set
	}

	/// Whether the trait is one the rules read, so that a change to it must reach the [`TraitSet`].
	pub fn is_read_by_rules(identifier: &str) -> bool {
		Trait::from_identifier(identifier).is_some()
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_trait_is_kept_once_in_the_order_it_was_given() {
		let known = KnownTraits::from_identifiers(&["base:handy", "base:smoker", "base:handy"]);
		assert_eq!(known.identifiers(), ["base:handy", "base:smoker"]);
	}

	#[test]
	fn removing_a_trait_reports_whether_it_was_there() {
		let mut known = KnownTraits::from_identifiers(&["base:weak"]);
		assert!(known.remove("base:weak"));
		assert!(!known.remove("base:weak"));
	}

	#[test]
	fn only_the_traits_the_rules_read_are_in_the_rule_set() {
		let known = KnownTraits::from_identifiers(&["base:handy", "base:organized"]);
		assert!(known.rule_traits().has(Trait::Organized));
		assert!(KnownTraits::is_read_by_rules("base:crafty"));
		assert!(!KnownTraits::is_read_by_rules("base:handy"));
	}
}
