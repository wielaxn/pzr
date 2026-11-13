/// The first seven fields of the information block an open video points to (spec/ui/video.md VD4 step 3, VD5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlockInfo {
	/// The picture's width in pixels.
	pub width: u32,
	/// The picture's height in pixels.
	pub height: u32,
	/// The number of frames.
	pub frame_count: u32,
	/// The frame to be shown next, counted from 1.
	pub frame: u32,
	/// The last frame decoded; [`BlockInfo::NONE_DECODED`] before the first decode.
	pub last_decoded: u32,
	/// The frame rate is `rate_numerator` over `rate_denominator`.
	pub rate_numerator: u32,
	pub rate_denominator: u32,
}

impl BlockInfo {
	/// What the last-decoded field holds before any frame was decoded (measured, spec/ui/video.md "black-box measurements" BB3).
	pub const NONE_DECODED: u32 = u32::MAX;

	/// Whether the frame to be shown has been decoded already.
	pub fn is_decoded(&self) -> bool {
		self.last_decoded == self.frame
	}
}
