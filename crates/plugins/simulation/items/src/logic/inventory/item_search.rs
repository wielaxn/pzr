//! What the finders look for (CO7, CO8): the match (any item, a type text, a category, a tag), how far the search reaches, and whether items
//! at condition 0 count. The Lua predicates are not here: the Lua layer asks them of the items this module lists, in the order listed.

use std::collections::HashSet;

use super::ids::{ContainerId, ItemId};
use super::item::Item;
use super::search::SearchScope;
use super::store::ItemStore;
use super::type_query::TypeQuery;

/// What an item must be to be found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Wanted {
	/// Every item: the finders that name no match and leave the choice to a function.
	Anything,
	/// An item type, a list of alternatives or a script type (`Axe/Apple`, `Type:Food`).
	TypeText(TypeQuery),
	/// The item's category as `getCategory` says it (`Food`, `Weapon`).
	Category(String),
	/// A tag in its stored form (`base:keyring`).
	Tag(String),
}

impl Wanted {
	/// The match of a type text.
	pub fn type_text(text: &str) -> Wanted {
		Wanted::TypeText(TypeQuery::parse(text))
	}
}

/// Whether a search counts items at condition 0 or less.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrokenItems {
	/// They are found like any other.
	Counted,
	/// They are passed over (the `contains(text)` and `findItem(text)` forms that are not asked to count them).
	Skipped,
}

/// One search: the match, the reach and the rule for broken items.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemSearch {
	pub wanted: Wanted,
	pub scope: SearchScope,
	pub broken: BrokenItems,
}

impl ItemSearch {
	/// A search that counts broken items.
	pub fn new(
		wanted: Wanted,
		scope: SearchScope,
	) -> ItemSearch {
		ItemSearch {
			wanted,
			scope,
			broken: BrokenItems::Counted,
		}
	}

	/// The same search, passing over broken items when `skip` is true.
	pub fn skipping_broken(
		mut self,
		skip: bool,
	) -> ItemSearch {
		self.broken = if skip {
			BrokenItems::Skipped
		} else {
			BrokenItems::Counted
		};
		self
	}
}

impl ItemStore {
	/// The items the search finds, in the order a first-match search would meet them. For a type text with alternatives each alternative is
	/// tried over the whole reach in the order written, so the item of the first alternative comes first (measured: `Axe/Apple` gives the axe
	/// in a bag before an apple of the list); an item that fits two alternatives comes once.
	pub fn find_items(
		&self,
		container: ContainerId,
		search: &ItemSearch,
	) -> Vec<ItemId> {
		let reach = self.search_order(container, search.scope);
		let reach: Vec<ItemId> = match search.broken {
			BrokenItems::Counted => reach,
			BrokenItems::Skipped => {
				reach.into_iter().filter(|&item| !self.item(item).condition().is_broken()).collect()
			}
		};
		match &search.wanted {
			Wanted::Anything => reach,
			Wanted::TypeText(query) => self.in_alternative_order(&reach, query),
			Wanted::Category(category) => {
				self.filtered(reach, |item| item.category_name() == category)
			}
			Wanted::Tag(tag) => self.filtered(reach, |item| item.facts().has_tag(tag)),
		}
	}

	fn filtered(
		&self,
		items: Vec<ItemId>,
		keep: impl Fn(&Item) -> bool,
	) -> Vec<ItemId> {
		items.into_iter().filter(|&item| keep(self.item(item))).collect()
	}

	fn in_alternative_order(
		&self,
		reach: &[ItemId],
		query: &TypeQuery,
	) -> Vec<ItemId> {
		let mut seen = HashSet::new();
		let mut found = Vec::new();
		for alternative in query.alternatives() {
			for &item in reach {
				if alternative.names(self.item(item)) && seen.insert(item) {
					found.push(item);
				}
			}
		}
		found
	}
}
