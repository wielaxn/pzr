//! Finding an item by its id (CO9).

use super::ids::{ContainerId, ItemId};
use super::search::SearchScope;
use super::store::ItemStore;

impl ItemStore {
	/// `getItemWithID`, `getItemWithIDRecursiv`: the first item with this id, in this container (and its bags, when asked), in search order.
	pub fn item_with_id(
		&self,
		container: ContainerId,
		id: i64,
		scope: SearchScope,
	) -> Option<ItemId> {
		self.search_order(container, scope)
			.into_iter()
			.find(|&item| i64::from(self.item(item).game_id()) == id)
	}
}
