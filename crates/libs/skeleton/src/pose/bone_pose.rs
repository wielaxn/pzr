use std::ops::{Deref, DerefMut};

use super::BoneTransform;
use crate::skeleton::Skeleton;

/// The local transform of every bone of a skeleton at one instant: what the sampler writes, the mixer blends and
/// `Skeleton::model_transforms` turns into model space. It derefs to a slice, so the functions that take `&[BoneTransform]` accept it.
#[derive(Debug, Clone, PartialEq)]
pub struct Pose {
	bones: Vec<BoneTransform>,
}

impl Pose {
	/// A pose of `len` identity transforms.
	pub fn identity(len: usize) -> Self {
		Self {
			bones: vec![BoneTransform::IDENTITY; len],
		}
	}

	/// The skeleton's rest pose.
	pub fn rest(skeleton: &Skeleton) -> Self {
		Self {
			bones: skeleton.rest_pose().to_vec(),
		}
	}
}

impl Deref for Pose {
	type Target = [BoneTransform];

	fn deref(&self) -> &[BoneTransform] {
		&self.bones
	}
}

impl DerefMut for Pose {
	fn deref_mut(&mut self) -> &mut [BoneTransform] {
		&mut self.bones
	}
}
