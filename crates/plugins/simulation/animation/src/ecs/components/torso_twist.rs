//! The angles of a person's spine twist.

/// The angle variables of the twist (animation-clips AC19), radians, east 0 and south a quarter turn like the body angle: the target twist
/// (from the body angle to the angle the character wants to face, short way round), the twist that follows it within the maximum twist,
/// and the shoulder twist that follows the twist more slowly and is the heading the upper body is turned to (AC19b). Only people carry it.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct TorsoTwist {
	pub target: f32,
	pub twist: f32,
	pub shoulder: f32,
}
