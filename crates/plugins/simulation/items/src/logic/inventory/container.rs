//! A container and who holds it.

use super::ids::ItemId;

/// The body location a bag worn by `setClothingItem_Back` is recorded at.
pub const BACK_LOCATION: &str = "base:back";

/// An item worn at a body location (`base:shoes`, `base:back`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WornItem {
	/// The body location in stored form (lower case, namespaced).
	pub location: String,
	pub item: ItemId,
}

/// What a character holds and wears that changes the weight of their inventory (W4, W6).
#[derive(Debug, Clone, PartialEq)]
pub struct Carrying {
	pub primary_hand: Option<ItemId>,
	pub secondary_hand: Option<ItemId>,
	/// Worn items, at most one per body location, in the order they were put on.
	pub worn: Vec<WornItem>,
	/// W7: the most weight the character carries before being over-encumbered.
	pub max_weight: f32,
}

impl Carrying {
	/// Whether the item is held in a hand or worn.
	pub fn has_equipped(
		&self,
		item: ItemId,
	) -> bool {
		self.is_held(item) || self.worn.iter().any(|worn| worn.item == item)
	}

	/// Whether the item is held in a hand.
	pub fn is_held(
		&self,
		item: ItemId,
	) -> bool {
		self.primary_hand == Some(item) || self.secondary_hand == Some(item)
	}
}

/// Whose container this is.
#[derive(Debug, Clone, PartialEq)]
pub enum Holder {
	/// A container on its own (script-made box, fridge, crate).
	Free,
	/// The inner container of a bag item.
	Item(ItemId),
	/// A character's own inventory.
	Character(Carrying),
}

/// A container: what it holds, the capacity it was set to, its weight reduction and its type.
#[derive(Debug, Clone, PartialEq)]
pub struct Container {
	pub(crate) set_capacity: i32,
	pub(crate) weight_reduction: i32,
	pub(crate) container_type: String,
	pub(crate) items: Vec<ItemId>,
	pub(crate) holder: Holder,
}

/// The container type of fridges and freezers (F4).
const FRIDGE_TYPE: &str = "fridge";
const FREEZER_TYPE: &str = "freezer";
/// A container nobody gave a type.
const UNTYPED: &str = "none";

impl Container {
	pub(super) fn new(
		holder: Holder,
		set_capacity: i32,
	) -> Container {
		Container {
			set_capacity,
			weight_reduction: 0,
			container_type: UNTYPED.to_owned(),
			items: Vec::new(),
			holder,
		}
	}

	/// `getItems`: the items inside, in the order they were added.
	pub fn items(&self) -> &[ItemId] {
		&self.items
	}

	/// Who holds the container.
	pub fn holder(&self) -> &Holder {
		&self.holder
	}

	/// `getWeightReduction`.
	pub fn weight_reduction(&self) -> i32 {
		self.weight_reduction
	}

	/// `isFridge`.
	pub fn is_fridge(&self) -> bool {
		self.container_type == FRIDGE_TYPE
	}

	/// `isFreezer`.
	pub fn is_freezer(&self) -> bool {
		self.container_type == FREEZER_TYPE
	}
}
