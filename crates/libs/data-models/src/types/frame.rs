use super::{IDENTITY_MATRIX, Matrix4};

/// One frame (a joint of the skeleton) of a DirectX text file.
///
/// Frames are listed depth first, a parent before its children, so a frame's parent always has a smaller index.
#[derive(Debug, Clone, PartialEq)]
pub struct Frame {
	/// The frame's name (a bone name in the animation files); empty for an unnamed frame.
	pub name: String,
	/// Index of the parent frame in the list, `None` for the first frame (the root).
	pub parent: Option<usize>,
	/// The rest transform relative to the parent frame, in the file's row-vector convention. The identity when the file gives none.
	pub rest: Matrix4,
}

impl Frame {
	/// A frame with no matrix of its own yet.
	pub fn new(name: String, parent: Option<usize>) -> Self {
		Self {
			name,
			parent,
			rest: IDENTITY_MATRIX,
		}
	}
}
