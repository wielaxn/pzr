//! Where a zombie stood at the end of the last animation step.

use pz_actors::placement::Position;

/// The place the zombie's animation last saw it at: the walk is played while the place changes from one tick to the next.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PreviousPlace(pub Position);
