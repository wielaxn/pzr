//! Looking through a container for items (CO3, CO7, CO8): the order a search visits, and what the plain type and category searches answer.
//! The finder family of the Lua class is built on [`ItemStore::search_order`].

use super::ids::{ContainerId, ItemId};
use super::store::ItemStore;
use super::type_text::TypeMatch;

/// How far a search reaches.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchScope {
	/// This container's own list.
	ThisContainer,
	/// This container's list, then each inner bag in list order, each bag the same way (every depth).
	WithBags,
	/// This container's list, then the lists of its inner bags in list order; the bags inside those are not looked into
	/// (`getNumberOfItem(text, false, true)`, measured).
	OneLevelOfBags,
}

impl ItemStore {
	/// The items a search of this scope looks at, in the order it looks (CO7).
	pub fn search_order(
		&self,
		container: ContainerId,
		scope: SearchScope,
	) -> Vec<ItemId> {
		self.search_with_holders(container, scope).into_iter().map(|(_, item)| item).collect()
	}

	/// [`ItemStore::search_order`] with the container whose list holds each item.
	pub fn search_with_holders(
		&self,
		container: ContainerId,
		scope: SearchScope,
	) -> Vec<(ContainerId, ItemId)> {
		let mut found = Vec::new();
		self.collect_in_order(container, scope, &mut found);
		found
	}

	fn collect_in_order(
		&self,
		container: ContainerId,
		scope: SearchScope,
		found: &mut Vec<(ContainerId, ItemId)>,
	) {
		let items = self.container(container).items();
		found.extend(items.iter().map(|&item| (container, item)));
		let scope_of_bags = match scope {
			SearchScope::ThisContainer => return,
			SearchScope::OneLevelOfBags => SearchScope::ThisContainer,
			SearchScope::WithBags => SearchScope::WithBags,
		};
		for &item in items {
			if let Some(inner) = self.item(item).inner_container() {
				self.collect_in_order(inner, scope_of_bags, found);
			}
		}
	}

	/// The items the type text names (short or full type, no alternatives), in search order: what `RemoveAll` and `RemoveOneOf` take.
	pub fn items_of_type(
		&self,
		container: ContainerId,
		text: &str,
		scope: SearchScope,
	) -> Vec<ItemId> {
		self.search_order(container, scope)
			.into_iter()
			.filter(|&item| TypeMatch::ShortOrFull.names(self.item(item), text))
			.collect()
	}
}
