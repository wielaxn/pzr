//! The stages of one picture.

use pz_entities::Stage;

/// The stages of the renderer's app, in the order a picture is made.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RenderStage {
	/// Reads what the picture needs from the request and the snapshot of the world.
	Extract,
	/// Decides what is drawn: the cut-away walls, the sprites of each square, where each lands and in which order.
	Plan,
	/// Compares the plan with the picture a canvas already holds.
	Check,
	/// Gives the sprites a place in the atlas and makes the draws.
	Canvas,
	/// Puts the canvas on the window. The window client runs its system (`show_canvas`) in its own app, on the thread that owns the swapchain.
	Compose,
}

impl RenderStage {
	/// Every stage, in order.
	pub const ALL: [RenderStage; 5] = [
		RenderStage::Extract,
		RenderStage::Plan,
		RenderStage::Check,
		RenderStage::Canvas,
		RenderStage::Compose,
	];
}

impl Stage for RenderStage {
	fn index(self) -> usize {
		self as usize
	}
}
