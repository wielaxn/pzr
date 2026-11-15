//! A version profile: the changes that turn the base API into the API of another patch.

use super::change::Change;
use crate::versions::{surface_file_of, version_text};

/// The API of one patch, as a list of changes over the base class set. The profile holds no class: the classes stay the single source.
#[derive(Clone)]
pub struct Profile {
	/// The patch as `major * 1000 + minor` (`42_024` is 42.24).
	pub version: i32,
	pub changes: Vec<Change>,
}

impl Profile {
	pub fn new(
		version: i32,
		changes: Vec<Change>,
	) -> Profile {
		Profile {
			version,
			changes,
		}
	}

	/// The changes in the order they apply: every move of a class last, so the other entries can name a class as the base knows it.
	pub fn ordered_changes(&self) -> impl Iterator<Item = &Change> {
		let is_move = |change: &&Change| matches!(change, Change::MoveClass { .. });
		self.changes.iter().filter(move |c| !is_move(c)).chain(self.changes.iter().filter(is_move))
	}

	/// The patch as text (`42.24`).
	pub fn label(&self) -> String {
		version_text(self.version)
	}

	/// The file name of this build's own surface list, which may be absent.
	pub fn surface_file(&self) -> String {
		surface_file_of(self.version)
	}
}
