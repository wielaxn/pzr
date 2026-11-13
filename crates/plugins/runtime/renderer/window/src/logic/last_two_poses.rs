//! A body's pose between its last two updates.
//!
//! pzr:dev D236 the bones of the body are drawn between the last two updates' poses by the fraction the place uses (one update behind), where the original draws the pose of the update itself
//!
//! The place and the facing of the player are blended between the last two updates (D050), so on a display faster than the updates every
//! picture moves. The bones are blended the same way, by the same fraction: otherwise the limbs would keep the last update's pose for
//! several pictures while the body glides. The pose is one update behind the game and never ahead of it; nothing is guessed. The blend is
//! the engine's own (positions and scales on the straight line, rotations by the rotation blend of the mixer, spec animation-clips AC12).
//! A pose on another skeleton than the one before it (or the first pose) is drawn as it is.

use pz_render_shared::character_model::BodyPose;

/// What the pose after the update before the last and after the last one were.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LastTwoPoses {
	pub previous: Option<BodyPose>,
	pub current: Option<BodyPose>,
}

impl LastTwoPoses {
	/// Takes the pose after a frame that ran `updates_run` updates. No update leaves the poses as they are. Any number of updates makes the
	/// old current pose the previous one. A body without a pose (no animation) has neither.
	pub fn after_updates(
		&mut self,
		now: Option<BodyPose>,
		updates_run: u32,
	) {
		if updates_run == 0 {
			return;
		}
		self.previous = self.current.take();
		self.current = now;
	}

	/// The pose `blend` of the way through the update after the last one's. Without a previous pose (the first update) it is the current one.
	pub fn blended(
		&self,
		blend: f64,
	) -> Option<BodyPose> {
		let current = self.current.as_ref()?;
		match self.previous.as_ref() {
			Some(previous) => Some(previous.blended_towards(current, blend as f32)),
			None => Some(current.clone()),
		}
	}
}

#[cfg(test)]
mod tests {
	use std::sync::Arc;

	use pz_render_shared::character_model::{BoneTransform, Skeleton};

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
	fn the_first_pose_is_drawn_as_it_is() {
		let skeleton = skeleton();
		let mut poses = LastTwoPoses::default();
		poses.after_updates(Some(pose_on(&skeleton, 1.0)), 1);
		assert_eq!(poses.blended(0.5), Some(pose_on(&skeleton, 1.0)));
	}

	#[test]
	fn a_frame_between_two_updates_is_blended_by_the_fraction_of_the_place() {
		let skeleton = skeleton();
		let mut poses = LastTwoPoses::default();
		poses.after_updates(Some(pose_on(&skeleton, 1.0)), 1);
		poses.after_updates(Some(pose_on(&skeleton, 3.0)), 1);
		assert_eq!(poses.blended(0.0), Some(pose_on(&skeleton, 1.0)));
		assert_eq!(poses.blended(1.0), Some(pose_on(&skeleton, 3.0)));
		let half = poses.blended(0.25).expect("a pose");
		assert!((half.local[0].position.x - 1.5).abs() < 1e-6);
	}

	#[test]
	fn a_frame_without_an_update_keeps_both_poses() {
		let skeleton = skeleton();
		let mut poses = LastTwoPoses::default();
		poses.after_updates(Some(pose_on(&skeleton, 1.0)), 1);
		poses.after_updates(Some(pose_on(&skeleton, 3.0)), 1);
		poses.after_updates(Some(pose_on(&skeleton, 9.0)), 0);
		assert_eq!(poses.blended(1.0), Some(pose_on(&skeleton, 3.0)));
	}

	#[test]
	fn a_pose_on_another_skeleton_is_drawn_as_it_is() {
		let mut poses = LastTwoPoses::default();
		poses.after_updates(Some(pose_on(&skeleton(), 1.0)), 1);
		let other = pose_on(&skeleton(), 3.0);
		poses.after_updates(Some(other.clone()), 1);
		assert_eq!(poses.blended(0.5), Some(other));
	}

	#[test]
	fn a_body_without_a_pose_has_none() {
		let mut poses = LastTwoPoses::default();
		poses.after_updates(None, 1);
		assert_eq!(poses.blended(0.5), None);
	}
}
