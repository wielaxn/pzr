//! Animation stage: every animator's tracks are sampled and mixed into a pose (animation-clips AC9 to AC12); a person's pose is then twisted
//! and re-parented (AC19b, AC20b).

use pz_entities::{Query, Res};

use crate::ecs::components::animation_kind::AnimationKind;
use crate::ecs::components::animation_pose::AnimationPose;
use crate::ecs::components::animator::Animator;
use crate::ecs::components::torso_twist::TorsoTwist;
use crate::ecs::components::twist_switch::TwistSwitch;
use crate::ecs::resources::animation_library::AnimationLibrary;
use crate::ecs::resources::clip_store::ClipStore;
use crate::logic::pose_finish::pose_finish;
use crate::logic::pose_mixing::mix_actor_pose;

/// The animator and pose of an actor, and the twist components that make it a person.
type ActorParts<'a> = (
	&'a AnimationKind,
	&'a Animator,
	&'a mut AnimationPose,
	Option<&'a TorsoTwist>,
	Option<&'a TwistSwitch>,
);

pub fn mix_poses(
	library: Res<AnimationLibrary>,
	clips: Res<ClipStore>,
	mut actors: Query<ActorParts<'_>>,
) {
	if clips.skeleton().is_none() {
		return;
	}
	for (kind, animator, pose, twist, switch) in actors.iter() {
		let Some(kind) = library.kind(&kind.0) else {
			continue;
		};
		let finish = pose_finish(twist, switch);
		pose.0 = mix_actor_pose(&animator.layers, kind, &clips, pose.0.as_ref(), &finish);
	}
}
