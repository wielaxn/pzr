use super::SKIN_PALETTE_SIZE;
use crate::skeleton::Skeleton;

/// Which bone of the animation skeleton moves each bone of a mesh. The mesh lists its bones by name; a mesh bone the skeleton does not
/// have gets the identity skin matrix.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkinBinding {
	skeleton_bone_of: Vec<Option<usize>>,
}

impl SkinBinding {
	/// Matches mesh bone names to the skeleton's bones, ignoring case.
	pub fn new<'a>(skeleton: &Skeleton, mesh_bones: impl IntoIterator<Item = &'a str>) -> Self {
		Self {
			skeleton_bone_of: mesh_bones
				.into_iter()
				.take(SKIN_PALETTE_SIZE)
				.map(|name| skeleton.index_of(name))
				.collect(),
		}
	}

	/// The skeleton bone that moves a mesh bone, `None` when the skeleton has no bone of that name.
	pub fn skeleton_bone_of(&self, mesh_bone: usize) -> Option<usize> {
		self.skeleton_bone_of[mesh_bone]
	}

	/// The number of mesh bones.
	pub fn len(&self) -> usize {
		self.skeleton_bone_of.len()
	}

	/// True when the mesh has no bones.
	pub fn is_empty(&self) -> bool {
		self.skeleton_bone_of.is_empty()
	}
}
