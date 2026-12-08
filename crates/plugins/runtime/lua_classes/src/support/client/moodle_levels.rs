//! The moodle levels of the character a panel follows, as the frame hands them to the panel (spec/ui/body-and-moodles.md BM1, BM7).

use super::moodle_kind::{MOODLE_KIND_COUNT, MoodleKind};

/// The level of every kind of moodle, 0 to 4; a kind the simulation has no rule for reads 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MoodleLevels {
	levels: [u8; MOODLE_KIND_COUNT],
}

impl Default for MoodleLevels {
	fn default() -> Self {
		MoodleLevels {
			levels: [0; MOODLE_KIND_COUNT],
		}
	}
}

impl MoodleLevels {
	pub fn level(
		&self,
		kind: MoodleKind,
	) -> u8 {
		self.levels[kind.index()]
	}

	pub fn set(
		&mut self,
		kind: MoodleKind,
		level: u8,
	) {
		self.levels[kind.index()] = level;
	}
}
