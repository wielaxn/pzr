//! Whether the player aims.

/// Whether the player aims (AIM-A): the aim input is held. What the animation plugin reads for its `aim` flag, and the renderer for the aim's
/// effect on the picture. Written by `player_aim` in the Movement stage of every tick, so what a reader sees before that system has run in a
/// tick is the flag of the update before: the camera's aim pan reads it so (AIM-C1, D057), through the host's `PlayedBody.aiming`, which the
/// client sets from this component after the ticks of each frame.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Aiming(pub bool);
