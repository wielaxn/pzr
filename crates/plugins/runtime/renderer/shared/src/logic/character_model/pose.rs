//! The pose of a body as the animation plugin gives it: the local transform of every bone of a skeleton.

use std::sync::Arc;

use pz_skeleton::{BoneTransform, Skeleton};

/// The skeleton a pose is made on and the local transform of each of its bones (the animation plugin's `AnimationPose` over the clip store's
/// skeleton). The renderer turns it into the skin palette of the body it draws.
#[derive(Debug, Clone)]
pub struct BodyPose {
	pub skeleton: Arc<Skeleton>,
	pub local: Arc<[BoneTransform]>,
}

impl PartialEq for BodyPose {
	fn eq(
		&self,
		other: &BodyPose,
	) -> bool {
		Arc::ptr_eq(&self.skeleton, &other.skeleton) && self.local == other.local
	}
}
