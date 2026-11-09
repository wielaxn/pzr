//! The movement the playing clips give the player.

/// The movement in squares a second that the animation's root motion gave in the last update, written by the animation plugin when it
/// animates the player: `(side, forward)` in the frame of the body (forward along the body angle, the side to its right); `None` until it
/// has. `player_step` moves the player by it when the speed source is the clips (`PlayerSpeedSource`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ClipSpeed(pub Option<(f64, f64)>);

/// The turn the playing clips gave the player in the last update: the angle in radians (positive towards south, the way the body angle
/// grows) with the rotation scale applied, and the weight of the clips that turn it (the stock's deferred angle delta and deferred rotation
/// weight). Written by the animation plugin; `player_turning` lets it replace the steady turn when the speed source is the clips.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ClipTurn(pub Option<(f64, f64)>);
