//! The weight a track has on the root-motion bone (animation-clips AC12, AC16; animation-state AS18).

use pz_skeleton::Skeleton;

use crate::ecs::resources::kind_animation::KindAnimation;
use crate::logic::pose_mixing::bone_weight_array;
use crate::types::TrackStep;

/// Sets each step's `root_bone_weight`: 1 on the root layer; on a sub-layer the weight its node gives the bone that carries the movement,
/// which is 0 for a node that lists neither that bone nor an ancestor of it (so an aim layer's idle clip leaves the walking clips'
/// movement alone).
pub fn set_root_bone_weights(
	steps: &mut [TrackStep],
	kind: &KindAnimation,
	skeleton: &Skeleton,
) {
	for step in steps.iter_mut().filter(|step| step.layer > 0) {
		let (Some(node), Some(bone)) =
			(kind.node(&step.state, step.node), skeleton.index_of(&step.deferred_bone))
		else {
			continue;
		};
		step.root_bone_weight = bone_weight_array(node, skeleton)[bone];
	}
}
