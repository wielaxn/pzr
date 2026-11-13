//! What one frame of the world build did.

use crate::logic::host::EventError;

/// What one call of [`WorldBuild::advance`] did.
#[derive(Debug, Default)]
pub struct Advance {
	/// The listeners that failed in the step.
	pub errors: Vec<EventError>,
	/// The last step has run.
	pub finished: bool,
}
