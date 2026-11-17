//! The part of a window climb that the character's own steps make (spec player-traversal TV11).

/// Where a window climb takes the character: the middle line of the window's square across the climb, and the square beyond the window's edge. The
/// animation plugin sets `crossing` when the start clip is over.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WindowSlide {
	/// The coordinate, across the climb's axis, that the character is eased to: the middle of the window's square.
	pub middle: f64,
	/// The column or row of the square beyond the window's edge, along the climb's axis.
	pub far_square: i32,
	/// The start clip is over: the character is moved across the edge until it stands in the far square.
	pub crossing: bool,
}
