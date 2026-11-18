//! The marker of a character that is shoving.

/// A character with this marker is in a shove: a bite that lands while it lasts is judged by the side the zombie is on (ZC4). The layer that
/// knows the character's action puts it on for the update the shove covers and takes it off.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Shoving;
