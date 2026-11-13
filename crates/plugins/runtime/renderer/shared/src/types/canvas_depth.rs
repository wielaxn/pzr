//! The depth and stencil picture of a canvas: what a body drawn over a part of the canvas is tested against.

/// The depth and stencil buffer a canvas was drawn with, and the key its depths are counted from. A canvas keeps its own: the window shows the
/// newest canvas that reaches a pass, not the last one drawn, so the depth of that canvas is what a body shown over it must meet.
#[derive(Clone)]
pub struct CanvasDepth {
	/// As large as the canvas, in [`CANVAS_DEPTH_FORMAT`](crate::view::CANVAS_DEPTH_FORMAT).
	pub texture: wgpu::Texture,
	/// The smallest tile depth key of the picture the canvas was drawn for (`DepthReferences::smallest_key`): a body's depth is counted from it too.
	pub smallest_key: i32,
}
