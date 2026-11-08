//! Marks the character a local player's ears follow.

use pz_core::LocalPlayerId;

/// The character this local player hears from: the listener of `LocalPlayerId` is where the character's position is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalListener(pub LocalPlayerId);
