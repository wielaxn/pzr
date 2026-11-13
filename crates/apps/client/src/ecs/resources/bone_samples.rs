//! The updates of the player's bones that the bone log has not written yet.

use crate::types::bone_sample::{BoneNames, BoneSample};

/// Which updates are noted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WantedUpdates {
	/// The first update, then every Nth after it (the numbering of the position log's `--position-log-every`).
	Every(u32),
	/// The updates a script's `shots` name: script update `u` is run update `settle + 1 + u`.
	Shots {
		settle: u64,
		shots: Vec<u64>,
	},
}

/// Made by `sample_player_bones` while the run keeps a bone log; the log's writer takes the samples after each frame.
#[derive(Debug)]
pub struct BoneSamples {
	pub wanted: WantedUpdates,
	/// Whether each track keeps its own local matrices (a dump does, the live log does not).
	pub keep_track_locals: bool,
	/// The skeleton's bone names, set by the first sample.
	pub names: Option<BoneNames>,
	pub waiting: Vec<BoneSample>,
}

impl BoneSamples {
	pub fn new(
		wanted: WantedUpdates,
		keep_track_locals: bool,
	) -> BoneSamples {
		BoneSamples {
			wanted,
			keep_track_locals,
			names: None,
			waiting: Vec::new(),
		}
	}

	/// Whether the update with this number is one that is noted.
	pub fn notes(
		&self,
		update: u64,
	) -> bool {
		match &self.wanted {
			WantedUpdates::Every(every) => {
				update.saturating_sub(1).is_multiple_of(u64::from((*every).max(1)))
			}
			WantedUpdates::Shots {
				settle,
				shots,
			} => update
				.checked_sub(settle + 1)
				.is_some_and(|script_update| shots.contains(&script_update)),
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn every_notes_the_first_update_and_each_nth_after_it() {
		let samples = BoneSamples::new(WantedUpdates::Every(3), false);
		let noted: Vec<u64> = (1..=10).filter(|update| samples.notes(*update)).collect();
		assert_eq!(noted, [1, 4, 7, 10]);
	}

	#[test]
	fn shots_are_script_updates_counted_after_the_settle() {
		let samples = BoneSamples::new(
			WantedUpdates::Shots {
				settle: 120,
				shots: vec![0, 90],
			},
			true,
		);
		assert!(samples.notes(121) && samples.notes(211));
		assert!(!samples.notes(120) && !samples.notes(212) && !samples.notes(1));
	}
}
