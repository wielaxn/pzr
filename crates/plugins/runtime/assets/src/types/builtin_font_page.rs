use std::sync::{Arc, OnceLock};

use super::live_picture::{LivePicture, LivePictureFrame};
use crate::logic::builtin_font::page_pixels;

/// The one picture a built-in font draws from: all its characters in white on a clear ground, made on the first request and then the same for the
/// run (so the picture never changes revision).
#[derive(Debug)]
pub struct BuiltinFontPage {
	scale: u32,
	pixels: OnceLock<Arc<Vec<u8>>>,
}

/// The revision of the picture: it never changes.
const REVISION: u64 = 1;

impl BuiltinFontPage {
	/// The page of the font at a scale (1 is the smallest).
	pub fn new(scale: u32) -> BuiltinFontPage {
		BuiltinFontPage {
			scale,
			pixels: OnceLock::new(),
		}
	}
}

impl LivePicture for BuiltinFontPage {
	fn size(&self) -> (u32, u32) {
		crate::logic::builtin_font::page_size(self.scale)
	}

	fn current(&self) -> LivePictureFrame {
		let pixels = self.pixels.get_or_init(|| Arc::new(page_pixels(self.scale))).clone();
		LivePictureFrame {
			revision: REVISION,
			pixels,
		}
	}
}
