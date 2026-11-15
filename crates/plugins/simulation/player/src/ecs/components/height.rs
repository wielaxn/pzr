//! The character's height above the level it stands on.

use crate::types::Fall;

/// The character's height above the whole level of its position (player-traversal TF1, PL-M4): 0 on a floor, between 0 and 1 on a stairs or
/// when a fall passes through the level. The character's height in levels is `level + above_level`. The fall is the one in progress.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Height {
	pub above_level: f64,
	pub fall: Option<Fall>,
}
