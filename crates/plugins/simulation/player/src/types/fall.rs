//! A fall in progress.

/// A fall in progress (player-traversal TF1).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fall {
	/// The speed downwards, in levels a second.
	pub speed: f64,
	/// The speed has reached the falling threshold: the character counts as falling (`bFalling`) and the fall is told to the animation.
	pub counts_as_falling: bool,
}

impl Fall {
	/// A fall that has just begun.
	pub const RELEASED: Fall = Fall {
		speed: 0.0,
		counts_as_falling: false,
	};
}
