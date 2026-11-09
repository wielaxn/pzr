use super::ClipBinding;
use super::channels::{sample_rotation, sample_vector};
use crate::clip::Clip;
use crate::pose::BoneTransform;
use crate::skeleton::Skeleton;

/// The pose of a clip at `seconds`: one local transform per bone of the skeleton, written to `out`.
///
/// A bone without a track, or a channel without keys, keeps the skeleton's rest value.
pub fn sample_clip(
	skeleton: &Skeleton,
	clip: &Clip,
	binding: &ClipBinding,
	seconds: f32,
	out: &mut [BoneTransform],
) {
	let tick = seconds * clip.ticks_per_second as f32;
	for (bone, rest) in skeleton.rest_pose().iter().enumerate() {
		out[bone] = match binding.track_of(bone) {
			Some(track_index) => sample_track(clip, track_index, tick, rest),
			None => *rest,
		};
	}
}

fn sample_track(clip: &Clip, track_index: usize, tick: f32, rest: &BoneTransform) -> BoneTransform {
	let track = &clip.bones[track_index];
	BoneTransform {
		position: sample_vector(clip.positions(track), tick).unwrap_or(rest.position),
		rotation: sample_rotation(clip.rotations(track), tick).unwrap_or(rest.rotation),
		scale: sample_vector(clip.scales(track), tick).unwrap_or(rest.scale),
	}
}
