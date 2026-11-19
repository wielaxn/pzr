//! Heavy items (PN3): what `dropHeavyItems` takes out of the hands. Spec: sim/player-inventory.md PN3, PN6.

use super::ids::ItemId;
use super::item_class::ItemClass;
use super::store::ItemStore;

/// The tag of items that are heavy whatever they are.
const HEAVY_TAG: &str = "base:heavyitem";

impl ItemStore {
	/// `isForceDropHeavyItem`: the item carries the heavy tag. A bag does not answer true (measured: the pane menu of the stock offers Unequip for a bag in a hand
	/// and for a worn bag, which it does not for an item that answers true), though a bag is heavy for the hands ([`ItemStore::is_heavy_item`]).
	pub fn is_forced_to_drop_as_heavy(
		&self,
		item: ItemId,
	) -> bool {
		self.item(item).facts().has_tag(HEAVY_TAG)
	}

	/// PN3: a bag is heavy, and so is an item with the heavy tag. (A generator, which PN3 also names, is a world object here and not an item.)
	pub fn is_heavy_item(
		&self,
		item: ItemId,
	) -> bool {
		let item = self.item(item);
		// pzr:dev D289 only bags and tagged items are heavy; a generator or corpse is a world object here
		item.class() == ItemClass::Container || item.facts().has_tag(HEAVY_TAG)
	}
}
