use super::{Frame, Material, Mesh};
use pz_skeleton::{BoneSpec, Clip, Mat4, Skeleton, SkeletonError};

/// What a DirectX text file holds: the frame tree (the skeleton), the meshes, the materials and the animation clips.
///
/// A model file has meshes and a skeleton; an animation file has a skeleton and one clip (and a leftover mesh the clip reader skips).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct XFile {
	/// The materials, in the file's order.
	pub materials: Vec<Material>,
	/// The frames, depth first.
	pub frames: Vec<Frame>,
	/// The meshes, in the file's order (the reader may have skipped them).
	pub meshes: Vec<Mesh>,
	/// The tick rate the file names, when it names one.
	pub ticks_per_second: Option<u32>,
	/// The clips (animation sets), in the file's order (the reader may have skipped them).
	pub clips: Vec<Clip>,
}

impl XFile {
	/// The material of that name, if the file defines it.
	pub fn material(&self, name: &str) -> Option<&Material> {
		self.materials.iter().find(|m| m.name == name)
	}

	/// The index of the frame of that name, matched ignoring case.
	pub fn frame_index(&self, name: &str) -> Option<usize> {
		self.frames
			.iter()
			.position(|f| f.name.eq_ignore_ascii_case(name))
	}

	/// The skeleton the frames make (at most 60 bones, spec animation-clips AC5).
	pub fn skeleton(&self) -> Result<Skeleton, SkeletonError> {
		let bones = self
			.frames
			.iter()
			.map(|frame| BoneSpec {
				name: frame.name.clone(),
				parent: frame.parent,
				rest: Mat4::from_cols_array(&frame.rest),
			})
			.collect();
		Skeleton::new(bones)
	}
}
