//! The version window a mod declares: the bounds of its `mod.info` (`versionMin`, `versionMax`).

use crate::versions::BASE_VERSION;

/// The game versions a mod says it runs on, as `major * 1000 + minor` numbers (`42_022` is 42.22), the same number the mod reader gives a
/// bound. A missing bound is open. Both bounds are inclusive.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VersionWindow {
	pub min: Option<i32>,
	pub max: Option<i32>,
}

impl VersionWindow {
	pub fn new(
		min: Option<i32>,
		max: Option<i32>,
	) -> VersionWindow {
		VersionWindow {
			min,
			max,
		}
	}

	/// Whether `version` lies inside the window.
	pub fn contains(
		&self,
		version: i32,
	) -> bool {
		self.min.is_none_or(|min| version >= min) && self.max.is_none_or(|max| version <= max)
	}

	/// Whether the base build lies inside the window: the mod loads as the stock loads it, with no profile.
	pub fn fits_base(&self) -> bool {
		self.contains(BASE_VERSION)
	}
}
