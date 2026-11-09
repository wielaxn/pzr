//! How far from the line of a wall the player is kept.

/// The clearance in squares (Q302): the player is kept at least this far from the line of a wall while it moves. Nothing, the default,
/// reproduces the original. The host sets it from the settings.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct WallClearance(pub f64);
