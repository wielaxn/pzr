//! A fence vault in progress.

use pz_collision::{Axis, Side};

use super::window_slide::WindowSlide;

/// A fence vault or a window climb in progress (player-traversal TV4, TV11): the side of the fence or window the character crosses, which fixes the
/// axis it moves along and the direction it faces.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VaultTravel {
	pub side: Side,
	/// The slide of a window climb; none for a fence.
	pub window: Option<WindowSlide>,
}

impl VaultTravel {
	/// A vault over a fence on `side`.
	pub fn over_fence(side: Side) -> VaultTravel {
		VaultTravel {
			side,
			window: None,
		}
	}

	/// A climb through a window across `side`.
	pub fn through_window(
		side: Side,
		slide: WindowSlide,
	) -> VaultTravel {
		VaultTravel {
			side,
			window: Some(slide),
		}
	}

	/// The axis the vault moves the character along.
	pub fn axis(self) -> Axis {
		self.side.axis()
	}

	/// The direction the character faces from the second update of the vault on (TV4 a).
	pub fn facing_angle(self) -> f64 {
		self.side.facing_angle()
	}
}
