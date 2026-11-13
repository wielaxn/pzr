//! The speed the game runs at, as the speed control of the game screen holds it.

/// What the program that runs the game reads each update: whether the game is paused and what the clock and every rate are scaled by
/// (spec/sim/live-start.md LS24).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GameSpeed {
	/// The speed index of the control: 0 paused, 1 normal, 2 to 4 the faster ones.
	pub index: i32,
	/// The factor the clock and every rate are scaled by: 1, or 5, 20 and 40 after the faster buttons.
	pub factor: f64,
}

impl GameSpeed {
	/// Whether no update runs.
	pub fn is_paused(&self) -> bool {
		self.index == 0
	}
}
