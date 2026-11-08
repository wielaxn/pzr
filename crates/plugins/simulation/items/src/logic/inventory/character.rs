//! What the container rules need to know about the character asking.

use crate::logic::capacity::CapacityTrait;

/// W7: the most weight a new character carries before any body update (the body spec gives the Strength dependence).
pub const NEW_CHARACTER_MAX_WEIGHT: f32 = 8.0;

/// The traits that change container capacity (C3).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CharacterTraits {
	pub organized: bool,
	pub disorganized: bool,
}

impl CharacterTraits {
	/// The trait that applies: `Organized` wins when a character has both.
	pub fn capacity_trait(&self) -> Option<CapacityTrait> {
		if self.organized {
			Some(CapacityTrait::Organized)
		} else if self.disorganized {
			Some(CapacityTrait::Disorganized)
		} else {
			None
		}
	}
}
