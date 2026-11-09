//! What the player stands on, as far as the speed reads it.

use crate::logic::variables::Surroundings;

/// What the player stands on, as far as the speed reads it. The world side of this (the tree on the square, the thermoregulator's
/// moodle) is not filled in yet: a player stands on open ground until the plugins that know it set this.
#[derive(Debug, Clone, Copy, Default)]
pub struct GroundUnderfoot(pub Surroundings);
