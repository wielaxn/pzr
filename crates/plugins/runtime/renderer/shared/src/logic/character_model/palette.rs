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

/// The body in its bind pose: the pose whose skin matrices are all the identity (`pz-skeleton`: the first instant of the clip `Bob_TPose`).
pub fn bind_pose_palette(model: &BodyModel) -> SkinPalette {
	SkinPalette::identity(model.bone_names.len())
}

/// The palette of a pose: `local_pose` is the local transform of every bone of `skeleton` (what the animation plugin keeps per actor).
pub fn skin_palette_of_pose(
	model: &BodyModel,
	skeleton: &Skeleton,
	local_pose: &[pz_skeleton::BoneTransform],
) -> SkinPalette {
	let mut model_space = vec![Mat4::IDENTITY; skeleton.len()];
	skeleton.model_transforms(local_pose, &mut model_space);
	let binding = SkinBinding::new(skeleton, model.bone_names.iter().map(String::as_str));
	let offsets: Vec<Mat4> = model.bone_offsets.iter().map(Mat4::from_cols_array).collect();
	let mut out = vec![Mat4::IDENTITY; binding.len()];
	skin_matrices(&model_space, &binding, &offsets, &mut out);
	SkinPalette {
		matrices: out.iter().map(Mat4::to_cols_array).collect(),
	}
}

/// The palette of the first instant of a clip of the install (`anims_X/<clip>.x`, for example `Bob/Bob_Idle`): a stand-in for a pose until the animation
/// plugin's reaches the renderer, and the pose the oracle numbers of a standing body are checked with.
pub fn clip_start_palette(
	install: &Path,
	model: &BodyModel,
	clip: &str,
) -> Result<SkinPalette, String> {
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
	Ok(skin_palette_of_pose(model, &skeleton, &pose))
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
}
