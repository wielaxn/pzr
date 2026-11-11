//! The skin palette a pose gives a body, and the bind pose.
//!
//! The palette holds one matrix per bone of the mesh (`models-formats.md` MF9: at most 60). A vertex follows its bones' matrices by its weights.
//! The animation plugin's `AnimationPose` is the local transform of every bone of the clip store's skeleton; [`skin_palette_of_pose`] turns it into the
//! palette, and that is the seam where the animated pose enters the drawing. Until a pose is given the body is drawn in its bind pose.

use std::path::Path;

use pz_data_models::x_text::read_clip_file;
use pz_skeleton::{
	BoneTransform, ClipBinding, Mat4, SKIN_PALETTE_SIZE, Skeleton, SkinBinding, sample_clip,
	skin_matrices,
};

use super::body_model::BodyModel;
use super::pose::BodyPose;

/// A matrix per bone of the mesh, column-major, in the order of [`BodyModel::bone_names`].
#[derive(Debug, Clone, PartialEq)]
pub struct SkinPalette {
	pub matrices: Vec<[f32; 16]>,
}

impl SkinPalette {
	/// A palette of identity matrices for `bones` bones: every vertex stays where the mesh stores it.
	pub fn identity(bones: usize) -> SkinPalette {
		SkinPalette {
			matrices: vec![Mat4::IDENTITY.to_cols_array(); bones.min(SKIN_PALETTE_SIZE)],
		}
	}
}

/// The skeleton of a body and where each of its bones stands in the body's bind pose, in the space of the mesh.
#[derive(Debug, Clone)]
pub struct BindPose {
	pub skeleton: std::sync::Arc<Skeleton>,
	pub model_space: Vec<Mat4>,
}

/// The bind pose of a body: the bones the body's mesh lists stand where their offset matrices put them (the offset undoes the bone's bind transform,
/// so it is inverted); the skeleton's other bones stand at the rest pose of the skeleton's file.
pub fn bind_pose_of(
	body: &BodyModel,
	skeleton: Skeleton,
) -> BindPose {
	let mut model_space = model_space_of_pose(&skeleton, skeleton.rest_pose());
	for (name, offset) in body.bone_names.iter().zip(&body.bone_offsets) {
		if let Some(bone) = skeleton.index_of(name) {
			model_space[bone] = Mat4::from_cols_array(offset).inverse();
		}
	}
	BindPose {
		skeleton: std::sync::Arc::new(skeleton),
		model_space,
	}
}

/// The body in its bind pose: the pose whose skin matrices are all the identity (`pz-skeleton`: the first instant of the clip `Bob_TPose`).
pub fn bind_pose_palette(model: &BodyModel) -> SkinPalette {
	SkinPalette::identity(model.bone_names.len())
}

/// Every bone of `skeleton` in the space of the mesh, in a pose: `local_pose` is the local transform of every bone (what the animation plugin keeps
/// per actor). The meshes of one character share these; each makes its own palette from them.
pub fn model_space_of_pose(
	skeleton: &Skeleton,
	local_pose: &[BoneTransform],
) -> Vec<Mat4> {
	let mut model_space = vec![Mat4::IDENTITY; skeleton.len()];
	skeleton.model_transforms(local_pose, &mut model_space);
	model_space
}

/// The palette of a mesh in a pose whose bones are `model_space`: one matrix for each bone of the mesh's own list. A skinned mesh's offsets undo
/// its bones' rest pose, so a bone that has not moved gives the identity; a static mesh's single offset is the identity, so its palette is its
/// carrying bone's own transform.
pub fn skin_palette_of_model_space(
	model: &BodyModel,
	skeleton: &Skeleton,
	model_space: &[Mat4],
) -> SkinPalette {
	let binding = SkinBinding::new(skeleton, model.bone_names.iter().map(String::as_str));
	let offsets: Vec<Mat4> = model.bone_offsets.iter().map(Mat4::from_cols_array).collect();
	let mut out = vec![Mat4::IDENTITY; binding.len()];
	skin_matrices(model_space, &binding, &offsets, &mut out);
	SkinPalette {
		matrices: out.iter().map(Mat4::to_cols_array).collect(),
	}
}

/// The palette of a pose: `local_pose` is the local transform of every bone of `skeleton` (what the animation plugin keeps per actor).
pub fn skin_palette_of_pose(
	model: &BodyModel,
	skeleton: &Skeleton,
	local_pose: &[pz_skeleton::BoneTransform],
) -> SkinPalette {
	skin_palette_of_model_space(model, skeleton, &model_space_of_pose(skeleton, local_pose))
}

/// The pose of the first instant of a clip of the install (`anims_X/<clip>.x`, for example `Bob/Bob_Idle`): a stand-in for the animation plugin's pose,
/// and the pose the oracle numbers of a standing body are checked with.
pub fn clip_start_pose(
	install: &Path,
	clip: &str,
) -> Result<BodyPose, String> {
	let folder = install.join("media/anims_X");
	let bytes = ["x", "X"]
		.iter()
		.find_map(|extension| std::fs::read(folder.join(format!("{clip}.{extension}"))).ok())
		.ok_or_else(|| format!("no clip file {clip} in {}", folder.display()))?;
	let file = read_clip_file(&bytes).map_err(|e| format!("{clip}: {e}"))?;
	let skeleton = file.skeleton().map_err(|e| format!("{clip}: {e}"))?;
	let clip = file.clips.first().ok_or_else(|| format!("{clip} has no animation"))?;
	let mut pose = vec![BoneTransform::IDENTITY; skeleton.len()];
	sample_clip(&skeleton, clip, &ClipBinding::new(&skeleton, clip), 0.0, &mut pose);
	Ok(BodyPose {
		skeleton: std::sync::Arc::new(skeleton),
		local: pose.into(),
	})
}

/// The palette of the body mesh in the first instant of a clip.
pub fn clip_start_palette(
	install: &Path,
	model: &BodyModel,
	clip: &str,
) -> Result<SkinPalette, String> {
	let pose = clip_start_pose(install, clip)?;
	Ok(skin_palette_of_pose(model, &pose.skeleton, &pose.local))
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_bind_pose_palette_is_all_identity_and_never_longer_than_the_shader_holds() {
		let palette = SkinPalette::identity(100);
		assert_eq!(palette.matrices.len(), SKIN_PALETTE_SIZE);
		assert!(palette.matrices.iter().all(|m| *m == Mat4::IDENTITY.to_cols_array()));
	}

	/// The bind pose of the body file: every bone of the body's mesh is where its offset matrix puts it (the inverse of the offset), so the body mesh
	/// in the bind pose has the identity for every bone, and the head bone stands at the head of the body, not at the origin.
	#[test]
	fn the_bind_pose_of_the_stock_body_is_the_identity_and_puts_the_head_bone_at_the_head() {
		use super::super::{BodySex, load_body_model, load_body_skeleton};
		let Ok(install) = pz_core::local_config::oracle_install() else {
			return;
		};
		for sex in [BodySex::Male, BodySex::Female] {
			let (Ok(model), Ok(skeleton)) =
				(load_body_model(&install, sex), load_body_skeleton(&install, sex))
			else {
				return;
			};
			let bind = bind_pose_of(&model, skeleton);
			let palette = skin_palette_of_model_space(&model, &bind.skeleton, &bind.model_space);
			let identity = Mat4::IDENTITY.to_cols_array();
			for (bone, matrix) in palette.matrices.iter().enumerate() {
				for (a, b) in matrix.iter().zip(identity) {
					assert!((a - b).abs() < 2e-4, "{sex:?} bone {bone}: {matrix:?}");
				}
			}
			let head = bind.skeleton.index_of("Bip01_Head").expect("the skeleton has a head");
			let height = bind.model_space[head].to_cols_array()[13];
			assert!((0.7..1.0).contains(&height), "{sex:?} head bone at {height}");
		}
	}
}
