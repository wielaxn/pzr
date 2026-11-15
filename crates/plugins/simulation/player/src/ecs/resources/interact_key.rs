//! The local player's interact key between updates.

use crate::types::InteractTimer;

/// The sampler of the local player's interact key (player-interaction PI1).
#[derive(Debug, Default)]
pub struct InteractKey(pub InteractTimer);
