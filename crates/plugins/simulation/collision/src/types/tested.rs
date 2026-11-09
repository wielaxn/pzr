//! The blocked side on each axis for one step.

use super::blocker::Blocker;
use super::side::Side;

/// The blocked side on each axis for one step.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Tested {
	pub(crate) across: Option<(Side, Blocker)>,
	pub(crate) down: Option<(Side, Blocker)>,
}

impl Tested {
	pub(crate) fn none(&self) -> bool {
		self.across.is_none() && self.down.is_none()
	}
}
