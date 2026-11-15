//! The updates of the played character's flags that the flag log has not written yet.

use crate::types::flag_sample::{FlagBox, FlagSample};

/// Made by `sample_player_flags` while the run keeps a flag log; the log's writer takes the samples after each frame.
#[derive(Debug)]
pub struct FlagSamples {
	/// The squares noted at each update.
	pub area: FlagBox,
	pub waiting: Vec<FlagSample>,
}

impl FlagSamples {
	pub fn over(area: FlagBox) -> FlagSamples {
		FlagSamples {
			area,
			waiting: Vec::new(),
		}
	}
}
