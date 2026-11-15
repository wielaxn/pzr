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

	/// `UseAndSync`: one use of the item is used up. A drainable loses a use and leaves its container when it is used up and not kept; a food
	/// loses a hundredth of its hunger and any other item, which has one use, leaves its container.
	pub fn use_up_one(
		&mut self,
		item: ItemId,
	) {
		if self.item(item).drainable().is_some() {
			self.use_drainable(item);
		} else if self.uses_left(item) > SINGLE_USE {
			self.take_one_use(item);
		} else {
			self.remove_item(item);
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
