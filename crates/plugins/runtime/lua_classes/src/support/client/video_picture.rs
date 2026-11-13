use pz_assets::{LivePicture, LivePictureFrame};
use pz_video::VideoClip;

/// A playing video as a picture the painter can draw: the clip's current frame.
#[derive(Debug)]
pub struct VideoPicture {
	clip: VideoClip,
}

impl VideoPicture {
	pub fn new(clip: VideoClip) -> VideoPicture {
		VideoPicture {
			clip,
		}
	}
}

impl LivePicture for VideoPicture {
	fn size(&self) -> (u32, u32) {
		self.clip.view_size()
	}

	fn current(&self) -> LivePictureFrame {
		let frame = self.clip.current_frame();
		LivePictureFrame {
			revision: frame.revision,
			pixels: frame.pixels,
		}
	}
}
