//! Where the played character was after the last two updates, for the camera that follows it.

use crate::play::PlayedPlace;

/// The place the game last reported for the character the camera follows; empty until there is one (a viewer has none).
#[derive(Debug, Default)]
pub struct PlayedCharacter(pub Option<PlayedPlace>);
