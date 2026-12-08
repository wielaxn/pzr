//! The items stuck in a zombie's body (spec `sim/weapon-melee.md` WM10): a knife a close kill left in it.

use pz_items::inventory::ItemId;

/// The items attached to a character's body, in the order they were attached. They left the killer's inventory and fall with the body.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AttachedItems(pub Vec<ItemId>);
