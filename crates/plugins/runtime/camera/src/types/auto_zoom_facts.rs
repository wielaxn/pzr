//! What the automatic zoom looks at.

/// Z4: what the automatic zoom looks at. The zombie terms are **unconfirmed**: the oracle's zombie never hunted the player.
#[derive(Debug, Clone, Copy, Default)]
pub struct AutoZoomFacts {
	/// The square the player stands on has a roof or a room.
	pub indoors: bool,
	/// A zombie that hunts the player and can be seen is within 6 tiles.
	pub hunting_zombie_near: bool,
	/// A zombie targeted the player within the last 5 seconds at normal speed.
	pub targeted_recently: bool,
	pub running_or_sprinting: bool,
	pub in_vehicle: bool,
	/// The shown pan.
	pub pan: (i32, i32),
}
