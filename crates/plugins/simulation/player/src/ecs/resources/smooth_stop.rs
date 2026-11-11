//! Whether a player that lets go of every key while its body still turns glides to a stop without the turning clip.

/// Q310: with this on, a player that releases every key while it still moves (faster than the glide limit) and while its body is still turning
/// towards the last key does not play the turn-in-place clip of the idle state: the sprint or run it was doing fades out as it does for a body
/// that is already straight, and the body turns by the steady step meanwhile. Off, the default, is the original: the turning clip takes the
/// movement's budget at once and the player stops dead, turns, and then slides on again as the clip fades. The host sets it from the settings.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SmoothStop(pub bool);
