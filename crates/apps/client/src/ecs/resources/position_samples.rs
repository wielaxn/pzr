//! The updates of the player that the position log has not written yet.

use crate::types::position_sample::PositionSample;

/// Made by `sample_player_position` while the run keeps a position log; the log's writer takes the samples after each frame.
#[derive(Debug)]
pub struct PositionSamples {
	/// Every Nth update is noted (1: all).
	pub every: u32,
	/// The place the player had at the update before, level included, for the speed.
	pub previous: Option<(f64, f64)>,
	pub waiting: Vec<PositionSample>,
}

impl PositionSamples {
	pub fn every(every: u32) -> PositionSamples {
		PositionSamples {
			every: every.max(1),
			previous: None,
			waiting: Vec::new(),
		}
	}

	/// Whether the update with this number is one that is noted: the first, then every Nth after it.
	pub fn notes(
		&self,
		update: u64,
	) -> bool {
		update.saturating_sub(1).is_multiple_of(u64::from(self.every))
	}
}
