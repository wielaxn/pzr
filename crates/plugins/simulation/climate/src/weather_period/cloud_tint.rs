//! The colour the clouds of a period take (spec weather WP-C).

use crate::types::color_slot::ColorSlot;

/// The tint of a period's clouds; the colours themselves are the script's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CloudTint {
	#[default]
	Reddish,
	Greenish,
	Blueish,
	Purplish,
	Tropical,
	Blizzard,
}

impl CloudTint {
	/// The manager's colour slot that holds this tint's colour.
	pub fn slot(self) -> ColorSlot {
		match self {
			CloudTint::Reddish => ColorSlot::CloudReddish,
			CloudTint::Greenish => ColorSlot::CloudGreenish,
			CloudTint::Blueish => ColorSlot::CloudBlueish,
			CloudTint::Purplish => ColorSlot::CloudPurplish,
			CloudTint::Tropical => ColorSlot::CloudTropical,
			CloudTint::Blizzard => ColorSlot::CloudBlizzard,
		}
	}
}
