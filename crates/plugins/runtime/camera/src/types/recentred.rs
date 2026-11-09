//! The offsets of the frame made by recentring on the character.

use crate::types::viewport::Viewport;

/// The centred offsets before the pan and the offsets shown with it (F1, P2).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Recentred {
	pub shown: (i32, i32),
	pub camera_level: f32,
	pub offscreen: (i32, i32),
	pub viewport: Viewport,
}
