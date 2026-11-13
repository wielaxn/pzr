//! The body angle the clips' movement was made at.

/// The body angle in radians (east 0, south a quarter turn) of the update the movement of [`ClipSpeed`](super::ClipSpeed) was made in:
/// the sum of the tracks' steps is turned by the angle the body had after that update's step, and the player is moved by it one update
/// later (animation-clips AC16a (3), AC16b). Written by the animation plugin beside `ClipSpeed`; `None` until it has, when `player_step`
/// takes the body angle it sees.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ClipTravelAngle(pub Option<f64>);
