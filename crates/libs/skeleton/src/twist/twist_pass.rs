use glam::Mat4;

use super::{TwistBones, full_turn, heading, turn_bone_about_vertical, twist_step};
use crate::pose::BoneTransform;
use crate::skeleton::Skeleton;

/// What a character's twist asks of the pose this update.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TwistRequest {
	/// The shoulder twist angle: the heading the upper body should have, radians (spec animation-clips AC19).
	pub twist_angle: f32,
	/// The shoulder twist weight (AC19a): 1 while aiming, 0.75 otherwise.
	pub weight: f32,
	/// Whether the character aims: the shoulders then turn a second time instead of the head.
	pub aiming: bool,
}

/// The twist of one update (spec animation-clips AC19b), on the mixed local transforms `locals` of a skeleton: the head's heading gives the
/// full turn to the twist angle, and each step of [`twist_step`] turns one twist bone in the order of [`TwistBones::steps`], children
/// following. Returns the full turn that was asked for, in radians.
pub fn twist_upper_body(
	skeleton: &Skeleton,
	bones: &TwistBones,
	locals: &mut [BoneTransform],
	request: &TwistRequest,
) -> f32 {
	let mut models = vec![Mat4::IDENTITY; skeleton.len()];
	skeleton.model_transforms(locals, &mut models);
	let turn = full_turn(request.twist_angle, heading(&models[bones.head]));
	let step = twist_step(turn, request.weight);
	for bone in bones.steps(request.aiming) {
		turn_bone_about_vertical(skeleton, &models, locals, bone, step);
		skeleton.model_transforms(locals, &mut models);
	}
	turn
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::skeleton::BoneSpec;
	use glam::{Quat, Vec3};
	use std::f32::consts::PI;

	/// A person's spine: the root, then pelvis, spine, shoulders, neck and head in a chain going up, with the head heading `head_degrees`.
	fn spine_with_head_heading(head_degrees: f32) -> (Skeleton, Vec<BoneTransform>) {
		let names = [
			"Bip01",
			"Bip01_Pelvis",
			"Bip01_Spine",
			"Bip01_Spine1",
			"Bip01_Neck",
			"Bip01_Head",
		];
		let skeleton = Skeleton::new(
			names
				.iter()
				.enumerate()
				.map(|(index, name)| BoneSpec {
					name: (*name).into(),
					parent: index.checked_sub(1),
					rest: Mat4::IDENTITY,
				})
				.collect(),
		)
		.unwrap();
		let mut locals = vec![
			BoneTransform {
				position: Vec3::new(0.0, 1.0, 0.0),
				..BoneTransform::IDENTITY
			};
			names.len()
		];
		// The reference axis (minus z) points along +z at heading 0: half a turn about the vertical, plus the wanted heading.
		locals[1].rotation = Quat::from_rotation_y(PI + head_degrees.to_radians());
		(skeleton, locals)
	}

	fn headings(skeleton: &Skeleton, locals: &[BoneTransform]) -> Vec<f32> {
		let mut models = vec![Mat4::IDENTITY; skeleton.len()];
		skeleton.model_transforms(locals, &mut models);
		models
			.iter()
			.map(|model| heading(model).to_degrees())
			.collect()
	}

	/// The turns of the five twist bones in degrees, Pelvis to Head.
	fn turns(head_degrees: f32, weight: f32, aiming: bool) -> Vec<f32> {
		let (skeleton, mut locals) = spine_with_head_heading(head_degrees);
		let before = headings(&skeleton, &locals);
		let bones = TwistBones::find(&skeleton).expect("the bones");
		twist_upper_body(
			&skeleton,
			&bones,
			&mut locals,
			&TwistRequest {
				twist_angle: 0.0,
				weight,
				aiming,
			},
		);
		let after = headings(&skeleton, &locals);
		(1..6)
			.map(|bone| wrap_degrees(after[bone] - before[bone]))
			.collect()
	}

	fn wrap_degrees(degrees: f32) -> f32 {
		(degrees + 180.0).rem_euclid(360.0) - 180.0
	}

	fn assert_close(got: &[f32], want: &[f32], tolerance: f32) {
		for (got, want) in got.iter().zip(want) {
			assert!((got - want).abs() <= tolerance, "{got:?} against {want:?}");
		}
	}

	/// AC19b: a head at 12.09 degrees and a twist angle of 0, weight 1, aiming: totals of 1, 2, 4, 5 and 5 steps of 3.02 degrees.
	#[test]
	fn aiming_turns_the_shoulders_twice() {
		assert_close(
			&turns(12.09, 1.0, true),
			&[-3.02, -6.04, -12.08, -15.10, -15.10],
			0.03,
		);
	}

	#[test]
	fn not_aiming_turns_the_head_instead() {
		assert_close(
			&turns(12.09, 1.0, false),
			&[-3.02, -6.04, -9.06, -12.08, -15.10],
			0.03,
		);
	}

	#[test]
	fn a_weight_of_three_quarters_gives_a_quarter_less() {
		assert_close(
			&turns(12.09, 0.75, true),
			&[-2.27, -4.53, -9.06, -11.33, -11.33],
			0.03,
		);
		assert_close(
			&turns(12.09, 0.75, false),
			&[-2.27, -4.53, -6.80, -9.06, -11.33],
			0.03,
		);
	}

	#[test]
	fn a_head_already_at_the_twist_angle_leaves_the_pose_alone() {
		let (skeleton, mut locals) = spine_with_head_heading(0.0);
		let before = locals.clone();
		let bones = TwistBones::find(&skeleton).expect("the bones");
		twist_upper_body(
			&skeleton,
			&bones,
			&mut locals,
			&TwistRequest {
				twist_angle: 0.0,
				weight: 1.0,
				aiming: true,
			},
		);
		for (after, before) in locals.iter().zip(&before) {
			assert!(after.rotation.dot(before.rotation).abs() > 0.999999);
			assert!((after.position - before.position).length() < 1e-5);
		}
	}

	#[test]
	fn a_head_pointing_opposite_to_the_twist_angle_is_not_turned() {
		assert_close(&turns(180.0, 1.0, true), &[0.0; 5], 0.01);
	}

	#[test]
	fn the_head_ends_further_round_than_asked_when_aiming() {
		// Aiming turns the head through 5 steps of a quarter: a quarter past the twist angle (AC19b).
		let (skeleton, mut locals) = spine_with_head_heading(12.0);
		let bones = TwistBones::find(&skeleton).expect("the bones");
		twist_upper_body(
			&skeleton,
			&bones,
			&mut locals,
			&TwistRequest {
				twist_angle: 0.0,
				weight: 1.0,
				aiming: true,
			},
		);
		let head = headings(&skeleton, &locals)[5];
		assert!((head + 3.0).abs() < 0.05, "{head}");
	}
}
