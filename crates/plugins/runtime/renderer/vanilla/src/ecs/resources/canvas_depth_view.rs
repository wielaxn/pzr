//! The depth and stencil buffer of the canvases, and the view of it one canvas is drawn with.

use pz_entities::Handoff;
use pz_render_shared::view::RenderError;

use crate::canvas_depth::CanvasDepth;

/// The depth and stencil buffer kept from one canvas to the next.
#[derive(Default)]
pub struct CanvasDepthSlot {
	pub kept: CanvasDepth,
}

/// The view the world pass draws the canvas of this picture with, or why there is none.
#[derive(Default)]
pub struct CanvasDepthView(pub Option<Result<wgpu::TextureView, RenderError>>);

impl Handoff for CanvasDepthView {
	fn clear(&mut self) {
		self.0 = None;
	}
}
