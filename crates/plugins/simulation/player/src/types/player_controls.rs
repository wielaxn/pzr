//! How the sneak key acts: the one control the engine decides (the stock has no option for it).

/// How the keys of the local player act beyond the stock's client options (those are `ControlOptions` of `pz-options`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlayerControls {
	/// A press of the sneak key flips sneaking (PL-I3, the stock's way). Off: the player sneaks while the key is held (the engine's
	/// extension D110; the stock has no option for it).
	pub sneak_toggles: bool,
}

impl PlayerControls {
	/// The stock's controls: sneak toggles.
	pub const STOCK: PlayerControls = PlayerControls {
		sneak_toggles: true,
	};
}

impl Default for PlayerControls {
	/// The stock's controls.
	fn default() -> PlayerControls {
		PlayerControls::STOCK
	}
}
