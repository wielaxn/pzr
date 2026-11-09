//! What one step came to.

use super::blocker::Blocker;
use super::collided_sides::CollidedSides;

/// What one step came to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StepOutcome {
	/// Where the player ends up.
	pub position: (f64, f64),
	/// The sides the full step was blocked on.
	pub collided: CollidedSides,
	/// What blocked the first blocked side, if the step was blocked.
	pub blocker: Option<Blocker>,
}
