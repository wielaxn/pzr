//! The depth and stencil buffer of the canvases: kept from one canvas to the next so a part of a canvas can be drawn again with the
//! depth the whole one was drawn with.

use pz_render_shared::gpu::GpuContext;
use pz_render_shared::view::RenderError;

use crate::targets::make_world_target;

const NO_KEPT_DEPTH: &str = "no depth and stencil buffer of this size is kept";

/// The depth and stencil view of the last canvas size drawn.
#[derive(Default)]
pub struct CanvasDepth {
	held: Option<(wgpu::TextureView, (u32, u32))>,
}

impl CanvasDepth {
	/// The view for canvases of `size`, made when the last one was of another size and kept for the next.
	pub fn view_for_new_canvas(
		&mut self,
		context: &GpuContext,
		size: (u32, u32),
	) -> wgpu::TextureView {
		if self.held.as_ref().is_none_or(|(_, have)| *have != size) {
			let target = make_world_target(context, size.0, size.1);
			self.held = Some((target.depth_view, size));
		}
		self.held.as_ref().expect("the view was just made").0.clone()
	}

	/// The view of the last canvas drawn, for drawing a part of it again; an error when it is not of this size.
	pub fn view_of_kept_canvas(
		&self,
		size: (u32, u32),
	) -> Result<wgpu::TextureView, RenderError> {
		self.held
			.as_ref()
			.filter(|(_, have)| *have == size)
			.map(|(view, _)| view.clone())
			.ok_or_else(|| RenderError(NO_KEPT_DEPTH.to_owned()))
	}
}
