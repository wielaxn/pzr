//! The hand models an action shows instead of the real hands (spec timed-actions TA12).

use pz_items::inventory::ItemId;

/// What one hand shows while the override stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HandModel {
	/// Nothing: the hand is shown empty (nil, or a blank model name).
	Empty,
	/// The model of an item.
	Item(ItemId),
	/// A model by name.
	Named(String),
}

impl HandModel {
	/// A model name from the Lua: a blank name means nothing.
	pub fn from_name(name: &str) -> HandModel {
		if name.trim().is_empty() {
			HandModel::Empty
		} else {
			HandModel::Named(name.to_owned())
		}
	}
}

/// The override an action set: the models the character shows for the primary and the secondary hand until the action's animation is stopped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HandOverride {
	pub primary: HandModel,
	pub secondary: HandModel,
}
