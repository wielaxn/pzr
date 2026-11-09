//! Whether the animation plugin plays the strafe clips.

/// Whether the animation plugin plays the strafe clips from the player's strafe variables, so that the player's step follows their travel
/// while aiming. The animation plugin sets it when it is added (the sum of the clips' root motion is the stock's step: the animation
/// plugin's `tests/aim_stock_motion.rs`). Without that plugin (`false`, the default) the aiming player moves by the speeds measured at each
/// angle to the facing (player-aiming AIM-S6) with the stock's start and stop (AIM-S8): deviation D111.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StrafeByClips(pub bool);
