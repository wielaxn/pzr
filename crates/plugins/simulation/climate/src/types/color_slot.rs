//! The named colours the climate manager and the weather period keep. The shipped scripts fill them in when the manager is made.

/// One of the fixed colours of the climate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ColorSlot {
	NightNoMoon,
	NightMoon,
	Fog,
	FogLegacy,
	FogNew,
	FogTintStorm,
	FogTintTropical,
	CloudReddish,
	CloudGreenish,
	CloudBlueish,
	CloudPurplish,
	CloudTropical,
	CloudBlizzard,
}

impl ColorSlot {
	/// Every slot, in the order the manager keeps them.
	pub const ALL: [ColorSlot; 13] = [
		ColorSlot::NightNoMoon,
		ColorSlot::NightMoon,
		ColorSlot::Fog,
		ColorSlot::FogLegacy,
		ColorSlot::FogNew,
		ColorSlot::FogTintStorm,
		ColorSlot::FogTintTropical,
		ColorSlot::CloudReddish,
		ColorSlot::CloudGreenish,
		ColorSlot::CloudBlueish,
		ColorSlot::CloudPurplish,
		ColorSlot::CloudTropical,
		ColorSlot::CloudBlizzard,
	];

	pub fn index(self) -> usize {
		self as usize
	}
}
