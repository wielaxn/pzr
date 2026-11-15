//! The pose an actor is drawn in when the arms of a held aim are kept in the aim pose through a tap of a movement key (Q339, `aim_arms_hold`).
//!
//! The drawn pose is mixed apart from the simulated one, from the same sampled tracks and with its own previous pose, so the simulated pose, the
//! clip weights and the root motion stay the stock's.

use crate::ecs::components::drawn_pose::DrawnPose;
use crate::ecs::resources::clip_store::ClipStore;
use crate::ecs::resources::kind_animation::KindAnimation;
use crate::logic::aim_arms_hold::{aim_arms_settled, aim_hold_tracks};
use crate::logic::pose_mixing::{mix_sampled, sample_all_tracks};
use crate::types::{Layer, PoseFinish};

/// The drawn pose of the update: the tracks of `layers` mixed on top of the drawn pose of the update before, with the aim pose held where the
/// aim is settled. `None` when the clip store has no skeleton.
pub fn mix_drawn_pose(
	layers: &[Layer],
	kind: &KindAnimation,
	clips: &ClipStore,
	before: &DrawnPose,
	aiming: bool,
	finish: &PoseFinish,
) -> Option<DrawnPose> {
	let skeleton = clips.skeleton()?;
	let aim_settled = aim_arms_settled(before.aim_settled, aiming, layers);
	let mut sampled = sample_all_tracks(layers, kind, clips, skeleton);
	// pzr:fix Q339 faithful.render.cosmetic.aim-arms-through-taps the drawn arms and spine take the aim pose through taps of a movement key, not the previous update's pose; the simulated pose is the stock's
	if aim_settled {
		sampled.extend(aim_hold_tracks(layers, kind, clips, skeleton));
	}
	Some(DrawnPose {
		pose: Some(mix_sampled(skeleton, &sampled, before.pose.as_ref(), finish)),
		aim_settled,
	})
}
