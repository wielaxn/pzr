//! The part of the window one local player draws into.

/// The part of the window one local player draws into, in window pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Viewport {
	pub left: i32,
	pub top: i32,
	pub width: i32,
	pub height: i32,
}
