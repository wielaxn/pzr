use std::sync::Arc;

/// A picture whose pixels the engine replaces while it runs: a playing video. The painter asks for the current pixels each frame and uploads them
/// again when the revision moved.
pub trait LivePicture: Send + Sync + std::fmt::Debug {
	/// The size of the picture in pixels; it does not change.
	fn size(&self) -> (u32, u32);

	/// The picture now: its revision (it changes with every new picture) and the red, green, blue, alpha bytes, top row first. The bytes are empty
	/// when there is nothing to draw (the picture was released); the painter draws nothing then.
	fn current(&self) -> LivePictureFrame;
}

/// One picture of a [`LivePicture`].
#[derive(Clone, Debug)]
pub struct LivePictureFrame {
	pub revision: u64,
	pub pixels: Arc<Vec<u8>>,
}
