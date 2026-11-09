//! Skin matrices (spec animation-clips AC14).

use super::SkinBinding;
use glam::Mat4;

/// The skin palette of a mesh: for each mesh bone its model transform times the mesh's rest offset (the inverse rest pose) of that bone.
/// `model` are the skeleton's model-space transforms, `offsets` the mesh's offset matrices, one per mesh bone; `out` gets one matrix per
/// mesh bone.
pub fn skin_matrices(model: &[Mat4], binding: &SkinBinding, offsets: &[Mat4], out: &mut [Mat4]) {
	for (mesh_bone, slot) in out.iter_mut().enumerate().take(binding.len()) {
		*slot = match binding.skeleton_bone_of(mesh_bone) {
			Some(bone) => model[bone] * offsets[mesh_bone],
			None => Mat4::IDENTITY,
		};
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::skeleton::{BoneSpec, Skeleton};
	use glam::Vec3;

	fn move_by(x: f32) -> Mat4 {
		Mat4::from_translation(Vec3::new(x, 0.0, 0.0))
	}

	#[test]
	fn the_rest_pose_gives_identity_skin_matrices_and_a_moved_bone_moves_its_vertices() {
		let skeleton = Skeleton::new(vec![
			BoneSpec {
				name: "Root".into(),
				parent: None,
				rest: Mat4::IDENTITY,
			},
			BoneSpec {
				name: "Arm".into(),
				parent: Some(0),
				rest: move_by(2.0),
			},
		])
		.unwrap();
		let mut locals = skeleton.rest_pose().to_vec();
		let mut model = vec![Mat4::IDENTITY; 2];
		let binding = SkinBinding::new(&skeleton, ["arm", "Missing"]);
		let offsets = [move_by(-2.0), move_by(-5.0)];
		let mut palette = [Mat4::IDENTITY; 2];

		skeleton.model_transforms(&locals, &mut model);
		skin_matrices(&model, &binding, &offsets, &mut palette);
		let at_rest = palette[0].transform_point3(Vec3::new(2.0, 1.0, 0.0));
		assert!((at_rest - Vec3::new(2.0, 1.0, 0.0)).length() < 1e-6);
		assert_eq!(palette[1], Mat4::IDENTITY);

		locals[1].position = Vec3::new(3.0, 0.0, 0.0);
		skeleton.model_transforms(&locals, &mut model);
		skin_matrices(&model, &binding, &offsets, &mut palette);
		let moved = palette[0].transform_point3(Vec3::new(2.0, 1.0, 0.0));
		assert!((moved - Vec3::new(3.0, 1.0, 0.0)).length() < 1e-6);
	}
}
