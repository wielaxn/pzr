use glam::{Mat4, Quat};

use crate::pose::BoneTransform;
use crate::skeleton::Skeleton;

/// Turns one bone about the vertical axis through its own origin by `angle` radians (spec animation-clips AC19b): a model-space turn that
/// adds `angle` to the heading of the bone's axes, written back as a new local transform against the parent's model matrix, so that every
/// child keeps its own local transform and follows. `models` are the model matrices of the pose before the turn, `locals` the local
/// transforms; the bone's local transform is replaced.
pub fn turn_bone_about_vertical(
	skeleton: &Skeleton,
	models: &[Mat4],
	locals: &mut [BoneTransform],
	bone: usize,
	angle: f32,
) {
	let turn = Mat4::from_quat(Quat::from_rotation_y(angle));
	let model = models[bone];
	let origin = model.w_axis;
	let mut turned = turn * model;
	turned.w_axis = origin;
	let parent_model = skeleton
		.parent(bone)
		.map_or(Mat4::IDENTITY, |parent| models[parent]);
	locals[bone] = BoneTransform::from_matrix(parent_model.inverse() * turned);
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::skeleton::BoneSpec;
	use glam::Vec3;

	fn two_bones() -> Skeleton {
		Skeleton::new(vec![
			BoneSpec {
				name: "a".into(),
				parent: None,
				rest: Mat4::IDENTITY,
			},
			BoneSpec {
				name: "b".into(),
				parent: Some(0),
				rest: Mat4::from_translation(Vec3::new(0.0, 0.0, 2.0)),
			},
		])
		.unwrap()
	}

	#[test]
	fn the_turn_keeps_the_bones_place_and_moves_its_children() {
		let skeleton = two_bones();
		let mut locals = skeleton.rest_pose().to_vec();
		locals[0].position = Vec3::new(1.0, 2.0, 3.0);
		let mut models = vec![Mat4::IDENTITY; 2];
		skeleton.model_transforms(&locals, &mut models);
		turn_bone_about_vertical(
			&skeleton,
			&models,
			&mut locals,
			0,
			std::f32::consts::FRAC_PI_2,
		);
		let mut after = vec![Mat4::IDENTITY; 2];
		skeleton.model_transforms(&locals, &mut after);
		assert!((after[0].w_axis - models[0].w_axis).length() < 1e-6);
		// The child was 2 units along z from the bone; a quarter turn toward +x puts it 2 units along +x.
		let child = after[1].w_axis.truncate() - after[0].w_axis.truncate();
		assert!(
			(child - Vec3::new(2.0, 0.0, 0.0)).length() < 1e-5,
			"{child}"
		);
	}

	#[test]
	fn a_child_turns_with_its_parent_without_changing_its_local_transform() {
		let skeleton = two_bones();
		let mut locals = skeleton.rest_pose().to_vec();
		let child_local = locals[1];
		let mut models = vec![Mat4::IDENTITY; 2];
		skeleton.model_transforms(&locals, &mut models);
		turn_bone_about_vertical(&skeleton, &models, &mut locals, 0, 0.5);
		assert_eq!(locals[1], child_local);
	}
}
