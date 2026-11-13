//! The pose of a body as the animation plugin gives it: the local transform of every bone of a skeleton.

use std::sync::Arc;

use pz_skeleton::{BoneTransform, Skeleton, blend_bones, pose_distance};

/// The skeleton a pose is made on and the local transform of each of its bones (the animation plugin's `AnimationPose` over the clip store's
/// skeleton). The renderer turns it into the skin palette of the body it draws.
#[derive(Debug, Clone)]
pub struct BodyPose {
	pub skeleton: Arc<Skeleton>,
	pub local: Arc<[BoneTransform]>,
}

impl BodyPose {
	/// The pose `fraction` of the way from this one to `current` (0 gives this pose, 1 gives `current`). Poses on different skeletons are not
	/// blended: `current` is taken as it is.
	pub fn blended_towards(
		&self,
		current: &BodyPose,
		fraction: f32,
	) -> BodyPose {
		if !Arc::ptr_eq(&self.skeleton, &current.skeleton) {
			return current.clone();
		}
		match blend_bones(&self.local, &current.local, fraction) {
			Some(bones) => BodyPose {
				skeleton: current.skeleton.clone(),
				local: Arc::from(bones),
			},
			None => current.clone(),
		}
	}
}

impl BodyPose {
	/// How far this pose is from `other` (the summed move and turn of the bones, see `pose_distance`); `None` on another skeleton.
	pub fn distance_from(
		&self,
		other: &BodyPose,
	) -> Option<f32> {
		if !Arc::ptr_eq(&self.skeleton, &other.skeleton) {
			return None;
		}
		pose_distance(&self.local, &other.local)
	}
}

impl PartialEq for BodyPose {
	fn eq(
		&self,
		other: &BodyPose,
	) -> bool {
		Arc::ptr_eq(&self.skeleton, &other.skeleton) && self.local == other.local
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn skeleton() -> Arc<Skeleton> {
		Arc::new(Skeleton::new(Vec::new()).expect("an empty skeleton"))
	}

	fn pose_on(
		skeleton: &Arc<Skeleton>,
		x: f32,
	) -> BodyPose {
		let mut bone = BoneTransform::IDENTITY;
		bone.position.x = x;
		BodyPose {
			skeleton: skeleton.clone(),
			local: Arc::from(vec![bone]),
		}
	}

	#[test]
	fn a_blend_between_poses_of_one_skeleton_is_the_straight_blend() {
		let skeleton = skeleton();
		let blended = pose_on(&skeleton, 1.0).blended_towards(&pose_on(&skeleton, 3.0), 0.25);
		assert!((blended.local[0].position.x - 1.5).abs() < 1e-6);
	}

	#[test]
	fn the_ends_of_the_blend_are_the_two_poses() {
		let skeleton = skeleton();
		let (previous, current) = (pose_on(&skeleton, 1.0), pose_on(&skeleton, 3.0));
		assert_eq!(previous.blended_towards(&current, 0.0), previous);
		assert_eq!(previous.blended_towards(&current, 1.0), current);
	}

	#[test]
	fn poses_of_different_skeletons_take_the_current_pose() {
		let (previous, current) = (pose_on(&skeleton(), 1.0), pose_on(&skeleton(), 3.0));
		assert_eq!(previous.blended_towards(&current, 0.5), current);
	}
}
