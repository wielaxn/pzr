//! A container and who holds it.

use super::attached::AttachedList;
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
	/// Worn items, at most one per body location, in the layering order of the body location group.
	pub worn: Vec<WornItem>,
	/// CE4: the attached list; none until the character is given one for a group of locations.
	pub attached: Option<AttachedList>,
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
	/// CO6: the pane's flag: set by every change of the list until the pane clears it.
	pub(crate) draw_dirty: bool,
	/// CO6: the network's flag: set by every change of the list.
	pub(crate) dirty: bool,
	/// Whether a character has looked through the container (a map container starts unexplored).
	pub(crate) explored: bool,
	/// C1: set for a container made fridge by its sprite (the type alone says so for most).
	pub(crate) fridge: bool,
	/// C3: set for the freezer part of a fridge.
	pub(crate) freezer: bool,
	/// Whether a character has taken from the container (the pane shows looted containers).
	pub(crate) looted: bool,
	/// C1, C3: the sounds and the places a sprite gives a container; none for a container no sprite made.
	pub(crate) sprite_facts: Option<Box<SpriteContainerFacts>>,
	/// The name a script gave the container (`setCustomName`); the loot window titles an entry by it when no text names the container's type (WC5).
	pub(crate) custom_name: Option<String>,
	/// R7: the accept function a script or `setAcceptItemFunction` gave this container itself; a container inside a bag item otherwise uses the bag's
	/// script.
	pub(crate) accept_function: Option<String>,
	/// R7: the one item category the container takes (`setOnlyAcceptCategory`); none takes every category.
	pub(crate) only_accept_category: Option<String>,
}

/// What a sprite says about a container besides its type and capacity: four sounds and where it sits in the furniture.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SpriteContainerFacts {
	pub put_sound: Option<String>,
	pub take_sound: Option<String>,
	pub open_sound: Option<String>,
	pub close_sound: Option<String>,
	/// `High` or `Low`: where the container sits.
	pub position: Option<String>,
	/// `High` or `Low`: where the freezer part sits.
	pub freezer_position: Option<String>,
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
			draw_dirty: true,
			dirty: true,
			explored: false,
			fridge: false,
			freezer: false,
			looted: false,
			sprite_facts: None,
			custom_name: None,
			accept_function: None,
			only_accept_category: None,
		}
	}

	/// `getItems`: the items inside, in the order they were added.
	pub fn items(&self) -> &[ItemId] {
		&self.items
	}

	/// `getCustomName`: the name a script gave the container.
	pub fn custom_name(&self) -> Option<&str> {
		self.custom_name.as_deref()
	}

	/// `getOnlyAcceptCategory`: the one item category the container takes, if one was set.
	pub fn only_accept_category(&self) -> Option<&str> {
		self.only_accept_category.as_deref()
	}

	/// Who holds the container.
	pub fn holder(&self) -> &Holder {
		&self.holder
	}

	/// CO6: an item came or went.
	pub(super) fn mark_changed(&mut self) {
		self.draw_dirty = true;
		self.dirty = true;
	}

	/// `isDrawDirty` (CO6).
	pub fn is_draw_dirty(&self) -> bool {
		self.draw_dirty
	}

	/// `isDirty` (CO6).
	pub fn is_dirty(&self) -> bool {
		self.dirty
	}

	/// `isExplored`.
	pub fn is_explored(&self) -> bool {
		self.explored
	}

	/// `getType`: the container's type text (`none` until something sets one).
	pub fn container_type(&self) -> &str {
		&self.container_type
	}

	/// Whether this exact item is in the list (CO1: the list is what holds an item, whatever the item's own link says).
	pub fn lists(
		&self,
		item: ItemId,
	) -> bool {
		self.items.contains(&item)
	}

	/// `getWeightReduction`.
	pub fn weight_reduction(&self) -> i32 {
		self.weight_reduction
	}

	/// `isFridge`: the type is `fridge` or the sprite made it one.
	pub fn is_fridge(&self) -> bool {
		self.fridge || self.container_type == FRIDGE_TYPE
	}

	/// `isFreezer`: the type is `freezer` or it is the freezer part of a fridge.
	pub fn is_freezer(&self) -> bool {
		self.freezer || self.container_type == FREEZER_TYPE
	}

	/// Whether a character has taken from the container.
	pub fn is_looted(&self) -> bool {
		self.looted
	}

	/// The sounds and places the sprite gave the container; none for a container no sprite made.
	pub fn sprite_facts(&self) -> Option<&SpriteContainerFacts> {
		self.sprite_facts.as_deref()
	}
}
