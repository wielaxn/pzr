//! Uses of an item as removal by type text counts them (CO5): a drainable and a food have several, every other item has one.

use super::ids::ItemId;
use super::store::ItemStore;

/// The uses of an item that is not used up bit by bit.
const SINGLE_USE: i32 = 1;

impl ItemStore {
	/// The uses the item has left: a drainable's, a food's, otherwise one.
	pub fn uses_left(
		&self,
		item: ItemId,
	) -> i32 {
		let item = self.item(item);
		match (item.drainable(), item.food()) {
			(Some(drainable), _) => drainable.current_uses(),
			(_, Some(food)) => food.current_uses(),
			_ => SINGLE_USE,
		}
	}

	/// Takes one use away from a drainable or a food; any other item is left as it is.
	pub fn take_one_use(
		&mut self,
		item: ItemId,
	) {
		let quirks = *self.quirks();
		let item = self.item_mut(item);
		if let Some(drainable) = item.drainable_mut() {
			drainable.use_once(&quirks);
		} else if let Some(food) = item.food_mut() {
			food.take_one_use();
		}
	}
}
