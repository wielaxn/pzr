use std::ops::Range;

use pz_assets::PictureId;

use super::clip_shape::ClipShape;
use super::draw_state::DrawState;

/// How a mark changes the stencil where it is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkChange {
	/// One more level: the pixels of the shape inside the clip so far take the next depth.
	Raise,
	/// One level less: the pixels of the innermost shape go back to the depth below.
	Lower,
}

/// One thing the painter does, in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
	/// Draws the quads `quads` of the plan (one batch: the same picture and state).
	Quads {
		picture: Option<PictureId>,
		state: DrawState,
		quads: Range<usize>,
	},
	/// Marks the stencil where it equals `reference`.
	Mark {
		change: MarkChange,
		shape: ClipShape,
		reference: u8,
	},
}
