use glam::Mat4;

use super::ReparentedBones;
use crate::mixer::{MixTrack, mix_bone};
use crate::pose::BoneTransform;
use crate::skeleton::Skeleton;

/// The re-parenting pass (spec animation-clips AC20b), after the twist: each bone of `bones`, in order, is made again from the live tracks
/// as the mix of the tracks makes a bone, but each track's transform of it is carried onto the new parent's current pose. For a track the
/// bone's own local matrix `P` and the model matrices `UA` of its old parent and `UB` of its new parent in that track give the placement
/// `MA^-1 MB UB^-1 UA P` with `MA` and `MB` the current model matrices of the old and the new parent (in this skeleton's column-vector order).
/// `tracks` are in mixing order; `previous` takes the weight the tracks leave over, as in the ordinary mix; `locals` are the mixed local
/// transforms and get the six bones replaced, one after the other, each seeing the ones before it.
pub fn reparent_bones(
	skeleton: &Skeleton,
	bones: &ReparentedBones,
	tracks: &[MixTrack<'_>],
	previous: Option<&[BoneTransform]>,
	locals: &mut [BoneTransform],
) {
	let mut models = vec![Mat4::IDENTITY; skeleton.len()];
	for reparented in &bones.0 {
		let Some(old_parent) = skeleton.parent(reparented.bone) else {
			continue;
		};
		skeleton.model_transforms(locals, &mut models);
		let current_change = models[old_parent].inverse() * models[reparented.new_parent];
		let placed = |track: &MixTrack<'_>| {
			let old = model_of(skeleton, track.pose, old_parent);
			let new = model_of(skeleton, track.pose, reparented.new_parent);
			let own = track.pose[reparented.bone].to_matrix();
			BoneTransform::from_matrix(current_change * new.inverse() * old * own)
		};
		let unchanged = locals[reparented.bone];
		locals[reparented.bone] = mix_bone(
			tracks,
			reparented.bone,
			previous.map(|pose| &pose[reparented.bone]),
			&unchanged,
			placed,
		);
	}
}

/// A bone's model matrix in one track's own pose.
fn model_of(skeleton: &Skeleton, pose: &[BoneTransform], bone: usize) -> Mat4 {
	let local = pose[bone].to_matrix();
	match skeleton.parent(bone) {
		Some(parent) => model_of(skeleton, pose, parent) * local,
		None => local,
	}
}
