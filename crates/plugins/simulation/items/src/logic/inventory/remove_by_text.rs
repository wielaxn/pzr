//! Removing items by type text (CO5): `Remove(text)`, `RemoveOneOf`, `RemoveAll`. An item with more than one use loses one use and stays listed.

use super::ids::{ContainerId, ItemId};
use super::search::SearchScope;
use super::store::ItemStore;
use super::type_text::TypeMatch;

/// What a removal by type text did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextRemoval {
	/// No item matched.
	Nothing,
	/// The item left the list.
	Removed(ItemId),
	/// The item lost one use and stays in the list.
	UseTaken(ItemId),
}

impl ItemStore {
	/// `Remove(text)` (CO5): the first item of this container whose short type is the text. An item with several uses loses one and stays; any
	/// other item leaves.
	pub fn remove_first_of_short_type(
		&mut self,
		container: ContainerId,
		text: &str,
	) -> TextRemoval {
		let found =
			self.first_listed(container, text, TypeMatch::ShortOnly, SearchScope::ThisContainer);
		let Some((holder, item)) = found else {
			return TextRemoval::Nothing;
		};
		let removal = self.remove_or_use_up(holder, item);
		// pzr:quirk Q332 faithful.items.remove-by-text an item that lost a use to removal by text stays listed but claims no container; the clean profile keeps its link
		if removal == TextRemoval::UseTaken(item) && self.quirks().remove_by_text_unlinks_item {
			self.item_mut(item).container = None;
		}
		removal
	}

	/// `RemoveOneOf(text)`, `RemoveOneOf(text, inBags)` (CO5): the first item whose short or full type is the text, in this container or (with
	/// `scope`) its bags. An item with several uses loses one, keeps its link and stays.
	pub fn remove_one_of(
		&mut self,
		container: ContainerId,
		text: &str,
		scope: SearchScope,
	) -> TextRemoval {
		match self.first_listed(container, text, TypeMatch::ShortOrFull, scope) {
			Some((holder, item)) => self.remove_or_use_up(holder, item),
			None => TextRemoval::Nothing,
		}
	}

	/// `RemoveAll(text)`, `RemoveAll(text, limit)` (CO5): removes the items of this container whose short or full type is the text, up to `limit`
	/// of them; gives the removed items in list order.
	pub fn remove_all_of_type(
		&mut self,
		container: ContainerId,
		text: &str,
		limit: Option<usize>,
	) -> Vec<ItemId> {
		let mut removed = self.items_of_type(container, text, SearchScope::ThisContainer);
		removed.truncate(limit.unwrap_or(usize::MAX));
		for &item in &removed {
			self.remove_listed(container, item);
		}
		removed
	}

	/// The first item in search order that the text names, with the container whose list holds it.
	fn first_listed(
		&self,
		container: ContainerId,
		text: &str,
		matching: TypeMatch,
		scope: SearchScope,
	) -> Option<(ContainerId, ItemId)> {
		self.search_with_holders(container, scope)
			.into_iter()
			.find(|&(_, item)| matching.names(self.item(item), text))
	}

	fn remove_or_use_up(
		&mut self,
		holder: ContainerId,
		item: ItemId,
	) -> TextRemoval {
		if self.uses_left(item) > 1 {
			self.take_one_use(item);
			return TextRemoval::UseTaken(item);
		}
		self.remove_listed(holder, item);
		TextRemoval::Removed(item)
	}
}
