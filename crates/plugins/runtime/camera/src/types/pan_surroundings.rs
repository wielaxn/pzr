//! What the choice of the pan source needs besides the facts.

use crate::types::viewport::Viewport;

/// What the choice needs besides the facts: the viewport, the mouse, the zoom, the picture size and the level.
#[derive(Debug, Clone, Copy)]
pub struct PanSurroundings {
	pub viewport: Viewport,
	pub mouse: (f32, f32),
	pub zoom: f32,
	pub offscreen: (i32, i32),
	pub player_level: f32,
}
