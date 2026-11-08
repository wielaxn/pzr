//! The atlas that lasts from picture to picture.

use crate::frame::{AtlasPacker, CanvasBudget};

/// The places of the sprites in the persistent atlas the canvas pictures share. Pictures of the harness path (a frame with an atlas of its
/// own) do not touch it.
pub struct CanvasAtlas(pub AtlasPacker);

impl CanvasAtlas {
	/// An atlas of the side `budget` allows.
	pub fn with_budget(budget: CanvasBudget) -> CanvasAtlas {
		CanvasAtlas(AtlasPacker::new(budget.atlas_side, budget.atlas_side))
	}
}
