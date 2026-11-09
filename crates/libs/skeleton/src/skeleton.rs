use std::collections::HashMap;

use crate::pose::BoneTransform;
use glam::Mat4;

/// The most bones the game reads from one skeleton: the skin palette and the key tables have 60 entries (spec animation-clips AC5).
pub const MAX_BONES: usize = 60;

/// A bone as the file readers describe it.
#[derive(Debug, Clone, PartialEq)]
pub struct BoneSpec {
	/// The bone's name (bones are matched by name ignoring case).
	pub name: String,
	/// The index of the parent bone, which must be smaller than the bone's own index; `None` for a root.
	pub parent: Option<usize>,
	/// The rest transform relative to the parent.
	pub rest: Mat4,
}

/// Why a skeleton could not be built.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SkeletonError {
	/// A bone names a parent that does not come before it.
	ParentNotBefore { bone: usize, parent: usize },
}

impl std::fmt::Display for SkeletonError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::ParentNotBefore { bone, parent } => {
				write!(
					f,
					"bone {bone} names parent {parent}, which does not come before it"
				)
			}
		}
	}
}

impl std::error::Error for SkeletonError {}

/// A skeleton: bones in parent-first order with their rest transforms.
#[derive(Debug, Clone)]
pub struct Skeleton {
	names: Vec<String>,
	parents: Vec<Option<usize>>,
	rest: Vec<BoneTransform>,
	by_name: HashMap<String, usize>,
}

impl Skeleton {
	/// Builds a skeleton from bones in parent-first order. Bones beyond the 60th are not read ([`MAX_BONES`]).
	pub fn new(bones: Vec<BoneSpec>) -> Result<Self, SkeletonError> {
		let mut skeleton = Self {
			names: Vec::new(),
			parents: Vec::new(),
			rest: Vec::new(),
			by_name: HashMap::new(),
		};
		for (index, bone) in bones.into_iter().take(MAX_BONES).enumerate() {
			if let Some(parent) = bone.parent.filter(|&parent| parent >= index) {
				return Err(SkeletonError::ParentNotBefore {
					bone: index,
					parent,
				});
			}
			skeleton
				.by_name
				.entry(bone.name.to_ascii_lowercase())
				.or_insert(index);
			skeleton.names.push(bone.name);
			skeleton.parents.push(bone.parent);
			skeleton.rest.push(BoneTransform::from_matrix(bone.rest));
		}
		Ok(skeleton)
	}

	/// The number of bones.
	pub fn len(&self) -> usize {
		self.names.len()
	}

	/// True for a skeleton without bones.
	pub fn is_empty(&self) -> bool {
		self.names.is_empty()
	}

	/// A bone's name.
	pub fn name(&self, bone: usize) -> &str {
		&self.names[bone]
	}

	/// A bone's parent.
	pub fn parent(&self, bone: usize) -> Option<usize> {
		self.parents[bone]
	}

	/// The rest transforms of all bones.
	pub fn rest_pose(&self) -> &[BoneTransform] {
		&self.rest
	}

	/// The index of the bone of that name, matched ignoring case. With two bones of one name the first wins.
	pub fn index_of(&self, name: &str) -> Option<usize> {
		if name.bytes().any(|b| b.is_ascii_uppercase()) {
			return self.by_name.get(&name.to_ascii_lowercase()).copied();
		}
		self.by_name.get(name).copied()
	}

	/// Turns local transforms into model-space transforms: each bone's local matrix times its parent's model matrix, from the root
	/// down (spec animation-clips AC14). `locals` and `out` have one entry per bone.
	pub fn model_transforms(&self, locals: &[BoneTransform], out: &mut [Mat4]) {
		for bone in 0..self.len() {
			let local = locals[bone].to_matrix();
			out[bone] = match self.parents[bone] {
				Some(parent) => out[parent] * local,
				None => local,
			};
		}
	}
}
