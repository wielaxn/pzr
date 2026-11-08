//! The stages of one request.

use pz_entities::Stage;

/// What the scene thread asks, in the order it asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SceneStage {
	/// The world around the window is loaded, and the held canvas is compared with the exact picture of the camera.
	Check,
	/// The held canvas is made the picture of the camera by drawing the part that changed again.
	Redraw,
	/// A canvas larger than the window is drawn around it.
	Larger,
	/// The canvas of the window itself is drawn (when the larger one disagrees with the exact picture, or when the window is the larger canvas).
	Window,
	/// The main thread is told what the canvas is.
	Answer,
}

impl SceneStage {
	/// Every stage, in the order a request runs them.
	pub const ALL: [SceneStage; 5] = [
		SceneStage::Check,
		SceneStage::Redraw,
		SceneStage::Larger,
		SceneStage::Window,
		SceneStage::Answer,
	];
}

impl Stage for SceneStage {
	fn index(self) -> usize {
		self as usize
	}
}
