use super::BoneTransform;
use crate::blend::blend_rotations;

/// The bones `fraction` of the way from `previous` to `current`: positions and scales on the straight line, rotations by the engine's
/// rotation blend (spec animation-clips AC12). A fraction of 0 gives `previous` and 1 gives `current` exactly. `None` when the two poses
/// are not of the same skeleton (the bone counts differ): there is nothing to blend.
pub fn blend_bones(
	previous: &[BoneTransform],
	current: &[BoneTransform],
	fraction: f32,
) -> Option<Vec<BoneTransform>> {
	if previous.len() != current.len() {
		return None;
	}
	let fraction = fraction.clamp(0.0, 1.0);
	if fraction == 0.0 {
		return Some(previous.to_vec());
	}
	if fraction == 1.0 {
		return Some(current.to_vec());
	}
	Some(
		previous
			.iter()
			.zip(current)
			.map(|(from, to)| blend_bone(from, to, fraction))
			.collect(),
	)
}

fn blend_bone(from: &BoneTransform, to: &BoneTransform, fraction: f32) -> BoneTransform {
	BoneTransform {
		position: from.position.lerp(to.position, fraction),
		rotation: blend_rotations(from.rotation, to.rotation, fraction),
		scale: from.scale.lerp(to.scale, fraction),
	}
}

#[cfg(test)]
mod tests {
	use glam::{Quat, Vec3};

	use super::*;

	fn bone(x: f32, degrees: f32, scale: f32) -> BoneTransform {
		BoneTransform {
			position: Vec3::new(x, 0.0, 0.0),
			rotation: Quat::from_rotation_y(degrees.to_radians()),
			scale: Vec3::splat(scale),
		}
	}

	#[test]
	fn a_fraction_of_zero_and_of_one_give_the_two_poses_exactly() {
		let previous = [bone(1.0, 10.0, 1.0), bone(0.3, 80.0, 2.0)];
		let current = [bone(3.0, 50.0, 1.5), bone(0.7, 120.0, 1.0)];
		assert_eq!(blend_bones(&previous, &current, 0.0).unwrap(), previous);
		assert_eq!(blend_bones(&previous, &current, 1.0).unwrap(), current);
	}

	#[test]
	fn a_fraction_between_blends_position_and_scale_straight_and_rotation_by_the_engine_blend() {
		let previous = [bone(1.0, 0.0, 1.0)];
		let current = [bone(3.0, 120.0, 2.0)];
		let blended = blend_bones(&previous, &current, 0.25).unwrap()[0];
		assert!((blended.position.x - 1.5).abs() < 1e-6);
		assert!((blended.scale.x - 1.25).abs() < 1e-6);
		assert!(
			blended
				.rotation
				.dot(Quat::from_rotation_y(30.0_f32.to_radians()))
				> 0.99999
		);
	}

	#[test]
	fn a_fraction_outside_zero_to_one_never_passes_the_poses() {
		let previous = [bone(1.0, 0.0, 1.0)];
		let current = [bone(3.0, 40.0, 1.0)];
		assert_eq!(blend_bones(&previous, &current, 1.7).unwrap(), current);
		assert_eq!(blend_bones(&previous, &current, -0.3).unwrap(), previous);
	}

	#[test]
	fn poses_of_different_bone_counts_are_not_blended() {
		let previous = [bone(1.0, 0.0, 1.0)];
		let current = [bone(3.0, 40.0, 1.0), bone(0.0, 0.0, 1.0)];
		assert!(blend_bones(&previous, &current, 0.5).is_none());
	}
}
