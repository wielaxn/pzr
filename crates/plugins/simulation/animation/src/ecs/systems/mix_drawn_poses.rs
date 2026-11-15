//! Animation stage: an actor that has a drawn pose gets it mixed after the simulated one (Q339); the simulated pose is not touched.

use pz_entities::{Query, Res};

use crate::ecs::components::animation_kind::AnimationKind;
use crate::ecs::components::animation_variables::AnimationVariables;
use crate::ecs::components::animator::Animator;
use crate::ecs::components::drawn_pose::DrawnPose;
use crate::ecs::components::torso_twist::TorsoTwist;
use crate::ecs::components::twist_switch::TwistSwitch;
use crate::ecs::resources::animation_library::AnimationLibrary;
use crate::ecs::resources::clip_store::ClipStore;
use crate::logic::drawn_pose::mix_drawn_pose;
use crate::logic::pose_finish::pose_finish;

/// The variable that says the aim input is held.
const AIM_VARIABLE: &str = "aim";

type DrawnParts<'a> = (
	&'a AnimationKind,
	&'a Animator,
	&'a AnimationVariables,
	&'a mut DrawnPose,
	Option<&'a TorsoTwist>,
	Option<&'a TwistSwitch>,
);

pub fn mix_drawn_poses(
	library: Res<AnimationLibrary>,
	clips: Res<ClipStore>,
	mut actors: Query<DrawnParts<'_>>,
) {
	for (kind, animator, variables, drawn, twist, switch) in actors.iter() {
		let Some(kind) = library.kind(&kind.0) else {
			continue;
		};
		let finish = pose_finish(twist, switch);
		let aiming = variables.flag(AIM_VARIABLE);
		if let Some(mixed) = mix_drawn_pose(&animator.layers, kind, &clips, drawn, aiming, &finish)
		{
			*drawn = mixed;
		}
	}
}
