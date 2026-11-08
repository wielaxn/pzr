//! The picture the host asks for.

use crate::types::picture_request::PictureRequest;

/// The request of the picture being made. The host puts one in before each tick of the renderer's app.
#[derive(Default)]
pub struct RenderRequest {
	request: Option<PictureRequest>,
}

impl RenderRequest {
	/// Asks for a picture.
	pub fn ask(
		&mut self,
		request: PictureRequest,
	) {
		self.request = Some(request);
	}

	/// The picture asked for.
	pub fn current(&self) -> &PictureRequest {
		self.request.as_ref().expect("the host asks for a picture before it ticks the renderer")
	}
}
