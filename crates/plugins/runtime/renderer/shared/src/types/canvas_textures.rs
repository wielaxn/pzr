//! The two pictures a canvas is drawn into, borrowed for one pass.

/// The colour layers and the depth and stencil buffer of one canvas.
#[derive(Clone, Copy)]
pub struct CanvasTextures<'a> {
	/// The layered colour texture ([`canvas_description`](crate::view::canvas_description)).
	pub colour: &'a wgpu::Texture,
	/// The depth and stencil buffer ([`canvas_depth_description`](crate::view::canvas_depth_description)), as large as the colour layers.
	pub depth: &'a wgpu::Texture,
}
