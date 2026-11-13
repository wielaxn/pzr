use std::sync::Arc;

/// The picture a clip shows now: red, green, blue, alpha bytes, top row first, `width * height * 4` of them, and a revision that changes with every
/// new picture so a drawer knows when to upload again.
#[derive(Clone, Debug)]
pub struct ClipFrame {
	/// Counts up with every published picture; 0 is the empty picture before the first frame.
	pub revision: u64,
	/// The frame number the picture is, counted from 1; 0 before the first frame.
	pub frame_number: u32,
	/// The pixels of the clip's view (see [`crate::VideoClip::view_size`]); empty after the clip is closed.
	pub pixels: Arc<Vec<u8>>,
}
