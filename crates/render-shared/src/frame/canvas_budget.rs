//! How much video memory the scrolling picture may use: the size of the persistent sprite atlas and how far a canvas reaches beyond the window.
//!
//! The picture is the same at every size; only how often a canvas has to be drawn whole changes (a smaller atlas fills sooner, a smaller
//! margin runs out sooner while the camera pans).

/// The side of the persistent atlas when the GPU has the room: 8192 squared, 335 MB with its depth picture, which holds the sprites of a
/// 1920 by 1080 canvas and of the canvases before it.
pub const FULL_ATLAS_SIDE: u32 = 8192;
/// The side of the persistent atlas and the largest canvas side when memory is short: 4096 squared is 84 MB.
pub const REDUCED_SIDE: u32 = 4096;
/// The video memory that has to be free for the full budget: the 335 MB atlas, the held canvas and the one drawn next (about 300 MB each
/// at the 8192 side limit, 75 MB at 1080p) and the window's own pictures, rounded up. A rule of thumb, not a measurement of the game.
pub const FULL_BUDGET_FREE_BYTES: u64 = 1536 * 1024 * 1024;
/// A canvas reaches half a window beyond the window on every side when the budget is full, a quarter when it is reduced.
const FULL_MARGIN_DIVISOR: i64 = 2;
const REDUCED_MARGIN_DIVISOR: i64 = 4;

/// The sizes the scrolling picture works with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CanvasBudget {
	/// The side of the persistent atlas.
	pub atlas_side: u32,
	/// The largest side of a canvas.
	pub max_canvas_side: u32,
	/// A canvas reaches at most the window's side divided by this beyond the window.
	pub margin_divisor: i64,
}

impl CanvasBudget {
	/// What a GPU with a large texture side limit and plenty of free memory gets (and the one the picture was first built with).
	pub const FULL: CanvasBudget = CanvasBudget {
		atlas_side: FULL_ATLAS_SIDE,
		max_canvas_side: FULL_ATLAS_SIDE,
		margin_divisor: FULL_MARGIN_DIVISOR,
	};

	/// What a GPU with little free memory gets.
	pub const REDUCED: CanvasBudget = CanvasBudget {
		atlas_side: REDUCED_SIDE,
		max_canvas_side: REDUCED_SIDE,
		margin_divisor: REDUCED_MARGIN_DIVISOR,
	};

	/// The budget for a GPU whose largest 2D texture side is `max_texture_side` and whose free video memory is `free_video_bytes` (`None`
	/// when it cannot be told: then the memory is taken to be enough). No side is larger than the texture limit.
	pub fn choose(max_texture_side: u32, free_video_bytes: Option<u64>) -> CanvasBudget {
		let room = free_video_bytes.is_none_or(|free| free >= FULL_BUDGET_FREE_BYTES);
		let wanted = if room && max_texture_side >= FULL_ATLAS_SIDE {
			CanvasBudget::FULL
		} else {
			CanvasBudget::REDUCED
		};
		wanted.limited_to(max_texture_side)
	}

	/// The same budget with no side beyond a GPU's texture limit.
	pub fn limited_to(self, max_texture_side: u32) -> CanvasBudget {
		CanvasBudget {
			atlas_side: self.atlas_side.min(max_texture_side),
			max_canvas_side: self.max_canvas_side.min(max_texture_side),
			..self
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	const GIB: u64 = 1024 * 1024 * 1024;

	#[test]
	fn a_large_limit_and_free_memory_give_the_full_budget() {
		assert_eq!(
			CanvasBudget::choose(8192, Some(8 * GIB)),
			CanvasBudget::FULL
		);
		assert_eq!(
			CanvasBudget::choose(16384, Some(2 * GIB)),
			CanvasBudget::FULL
		);
	}

	#[test]
	fn memory_that_cannot_be_told_is_taken_to_be_enough() {
		assert_eq!(CanvasBudget::choose(8192, None), CanvasBudget::FULL);
	}

	#[test]
	fn little_free_memory_gives_the_reduced_budget() {
		assert_eq!(CanvasBudget::choose(8192, Some(GIB)), CanvasBudget::REDUCED);
		assert_eq!(CanvasBudget::choose(8192, Some(0)), CanvasBudget::REDUCED);
	}

	#[test]
	fn a_small_texture_limit_gives_the_reduced_budget_or_less() {
		assert_eq!(
			CanvasBudget::choose(4096, Some(8 * GIB)),
			CanvasBudget::REDUCED
		);
		let tiny = CanvasBudget::choose(2048, Some(8 * GIB));
		assert_eq!((tiny.atlas_side, tiny.max_canvas_side), (2048, 2048));
	}
}
