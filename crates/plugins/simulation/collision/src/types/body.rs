//! A character as the separation sees it.

/// A character as the separation sees it: its place in squares and its width.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Body {
	pub x: f64,
	pub y: f64,
	/// The height in levels (a level is one unit).
	pub z: f64,
	pub width: f64,
}
