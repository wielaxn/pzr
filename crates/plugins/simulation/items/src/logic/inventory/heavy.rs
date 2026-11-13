//! Heavy items (PN3): what `dropHeavyItems` takes out of the hands. Spec: sim/player-inventory.md PN3, PN6.

use super::ids::ItemId;
use super::item_class::ItemClass;
use super::store::ItemStore;

/// The tag of items that are heavy whatever they are.
const HEAVY_TAG: &str = "base:heavyitem";

impl ItemStore {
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
