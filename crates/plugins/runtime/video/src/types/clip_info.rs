/// The size, length and rate of a video: what the file's own header says and what the library's information block says (spec/ui/video.md VD5 to VD7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClipInfo {
	/// The picture's width in pixels.
	pub width: u32,
	/// The picture's height in pixels.
	pub height: u32,
	/// The number of frames.
	pub frame_count: u32,
	/// The frame rate is `rate_numerator` over `rate_denominator` frames per second.
	pub rate_numerator: u32,
	pub rate_denominator: u32,
}

impl ClipInfo {
	/// The frame rate in frames per second; 0 when the file gives no divisor.
	pub fn frames_per_second(&self) -> f64 {
		if self.rate_denominator == 0 {
			return 0.0;
		}
		f64::from(self.rate_numerator) / f64::from(self.rate_denominator)
	}

	/// Whether the numbers can play: a picture, at least one frame and a rate.
	pub fn is_playable(&self) -> bool {
		self.width > 0 && self.height > 0 && self.frame_count > 0 && self.frames_per_second() > 0.0
	}
}
