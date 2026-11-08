//! The finished picture.

use crate::types::picture_result::PictureResult;

/// What the last tick made. The host takes it after the tick.
#[derive(Default)]
pub struct PictureOutput {
	result: Option<PictureResult>,
}

impl PictureOutput {
	pub fn put(
		&mut self,
		result: PictureResult,
	) {
		self.result = Some(result);
	}

	pub fn take(&mut self) -> Option<PictureResult> {
		self.result.take()
	}
}
