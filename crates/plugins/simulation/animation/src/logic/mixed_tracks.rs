//! The tracks an actor's pose is mixed from, named, for a log of the bones (`--bone-log`, `--bone-dump` of the client).

use pz_skeleton::{
	BoneTransform, Mat4, MixTrack, Pose, Skeleton, normalise_first_layer, select_tracks,
};

use crate::ecs::resources::clip_store::ClipStore;
use crate::ecs::resources::kind_animation::KindAnimation;
use crate::logic::aim_arms_hold::aim_hold_tracks;
use crate::logic::pose_mixing::sample_all_tracks;
use crate::types::Layer;

/// A track the mixer used, in the mixing order: the clip it plays and where, its blend weight, the weight it has on each bone, and the
/// local transform of every bone the clip gives at that time.
#[derive(Debug, Clone, PartialEq)]
pub struct MixedTrack {
	pub clip: String,
	pub time: f32,
	pub layer: u8,
	pub weight: f32,
	/// One weight per bone: all 1 on the root layer.
	pub bone_weights: Vec<f32>,
	pub pose: Pose,
}

/// The tracks of `layers` as the mixer takes them: the same sampling, the same selection and order as [`super::pose_mixing::mix_actor_pose`],
/// and, for the first mix of an actor (`first_mix`: it has no pose of the update before), the same scaling of the root layer's weights. With
/// `aim_settled` (the actor's drawn pose has its aim settled, [`super::aim_arms_hold`]) the tracks that hold the aim pose are in the list too.
pub fn mixed_tracks(
	layers: &[Layer],
	kind: &KindAnimation,
	clips: &ClipStore,
	first_mix: bool,
	aim_settled: bool,
) -> Vec<MixedTrack> {
	let Some(skeleton) = clips.skeleton() else {
		return Vec::new();
	};
	let mut sampled = sample_all_tracks(layers, kind, clips, skeleton);
	if aim_settled {
		sampled.extend(aim_hold_tracks(layers, kind, clips, skeleton));
	}
	let mut tracks: Vec<MixTrack<'_>> = sampled
		.iter()
		.map(|track| MixTrack {
			layer: track.layer,
			priority: track.priority,
			weight: track.weight,
			finished: track.finished,
			bone_weights: track.bone_weights.as_deref(),
			pose: &track.pose,
		})
		.collect();
	select_tracks(&mut tracks);
	if first_mix {
		normalise_first_layer(&mut tracks);
	}
	tracks
		.iter()
		.filter_map(|mixed| {
			let source = sampled.iter().find(|track| std::ptr::eq(&*track.pose, mixed.pose))?;
			Some(MixedTrack {
				clip: source.clip.to_owned(),
				time: source.time,
				layer: mixed.layer,
				weight: mixed.weight,
				bone_weights: source
					.bone_weights
					.clone()
					.unwrap_or_else(|| vec![1.0; skeleton.len()]),
				pose: source.pose.clone(),
			})
		})
		.collect()
}

impl MixedTrack {
	/// The clip's own local matrix of every bone, each as [`matrix_rows`].
	pub fn local_rows(&self) -> Vec<[f32; 16]> {
		self.pose.iter().map(|bone| matrix_rows(bone.to_matrix())).collect()
	}
}

/// A matrix as 16 numbers in rows: the translation is in the numbers 3, 7 and 11 (the layout of the stock's bone dumps).
pub fn matrix_rows(matrix: Mat4) -> [f32; 16] {
	matrix.transpose().to_cols_array()
}

/// A bone's local matrix and its model matrix, each as [`matrix_rows`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoneMatrices {
	pub local: [f32; 16],
	pub model: [f32; 16],
}

/// The local and model matrices of every bone of a pose of `skeleton`.
pub fn pose_matrices(
	skeleton: &Skeleton,
	locals: &[BoneTransform],
) -> Vec<BoneMatrices> {
	let mut models = vec![Mat4::IDENTITY; skeleton.len()];
	skeleton.model_transforms(locals, &mut models);
	locals
		.iter()
		.zip(models)
		.map(|(local, model)| BoneMatrices {
			local: matrix_rows(local.to_matrix()),
			model: matrix_rows(model),
		})
		.collect()
}
