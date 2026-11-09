//! The sides the last step was blocked on.

use crate::types::{Blocker, CollidedSides};

/// The sides the last step was blocked on, and by what (the character's collided flags).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Collided {
	pub sides: CollidedSides,
	pub blocker: Option<Blocker>,
}
