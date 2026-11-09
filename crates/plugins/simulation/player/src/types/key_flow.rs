//! What one gait key did since the last update.

/// What one gait key did since the last update.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct KeyFlow {
	/// The key is down now.
	pub down: bool,
	/// How many times it went down since the last update (a tap that is up again at the update still counts).
	pub presses: u32,
}

impl KeyFlow {
	/// The presses of the update: a key held now that was not at the last update went down too, whether or not a press was counted.
	pub fn presses_given(
		self,
		was_down: bool,
	) -> u32 {
		self.presses.max(u32::from(self.down && !was_down))
	}
}
