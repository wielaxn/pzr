//! The facts the sprint fall trigger reads.

use super::blocker::Blocker;
use super::collided_sides::CollidedSides;
use super::side::Side;

/// The facts the trigger reads.
#[derive(Debug, Clone, Copy)]
pub struct WallHitInputs {
	pub sprinting: bool,
	pub collided: CollidedSides,
	pub blocker: Option<Blocker>,
	/// The 8-direction facing, when it is exactly one of the four cardinal directions.
	pub facing: Option<Side>,
	pub vaulting: bool,
	/// A fall began less than [`NO_SECOND_FALL_UNITS`](crate::logic::wall_hit::NO_SECOND_FALL_UNITS) ago.
	pub recently_fell: bool,
}
