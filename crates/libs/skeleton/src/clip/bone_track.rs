use std::ops::Range;

/// The keys of one animated bone inside a [`super::Clip`]: three ranges into the clip's key lists.
///
/// Every stock bone has all three lists (rotation, scale, position); a list may be empty in a mod's file, and the sampler then uses the
/// bone's rest value for it.
#[derive(Debug, Clone, PartialEq)]
pub struct BoneTrack {
	/// The bone's name as the file writes it (bones are matched ignoring case).
	pub bone: String,
	/// The range of the clip's rotation keys.
	pub rotation: Range<u32>,
	/// The range of the clip's scale keys.
	pub scale: Range<u32>,
	/// The range of the clip's position keys.
	pub position: Range<u32>,
}
