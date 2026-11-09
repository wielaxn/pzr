/// Which parts of a DirectX text file the reader keeps. The frames, the materials and the tick rate are always kept; a part that is not wanted
/// is skipped without being decoded, which is what makes the 2,232 clip files fast to load.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct XParts {
	/// Keep the meshes (a clip file's leftover mesh is not needed).
	pub meshes: bool,
	/// Keep the animation sets (a model file's are not needed).
	pub clips: bool,
}

impl XParts {
	/// Everything the file holds.
	pub const ALL: Self = Self {
		meshes: true,
		clips: true,
	};
	/// The skeleton and the meshes (a model file).
	pub const MODEL: Self = Self {
		meshes: true,
		clips: false,
	};
	/// The skeleton and the animation sets (a clip file).
	pub const CLIP: Self = Self {
		meshes: false,
		clips: true,
	};
}
