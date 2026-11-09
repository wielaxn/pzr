//! What the camera follows: a place in squares and a height.

/// What the camera follows: a place in squares and the level the camera looks from.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FollowedPlace {
	pub x: f32,
	pub y: f32,
	/// The character's own height in levels, continuous on stairs.
	pub z: f32,
}
