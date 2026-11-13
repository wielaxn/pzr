use glam::Quat;

use super::BoneTransform;

/// How far apart two poses of one skeleton are: the sum over the bones of the distance between the two positions and the angle between
/// the two rotations (radians). Zero for equal poses. `None` when the bone counts differ. A measure for tests and traces, not a rule of
/// the game.
pub fn pose_distance(first: &[BoneTransform], second: &[BoneTransform]) -> Option<f32> {
	if first.len() != second.len() {
		return None;
	}
	Some(
		first
			.iter()
			.zip(second)
			.map(|(a, b)| bone_distance(a, b))
			.sum(),
	)
}

fn bone_distance(first: &BoneTransform, second: &BoneTransform) -> f32 {
	first.position.distance(second.position) + angle_between(first.rotation, second.rotation)
}

/// The angle between two rotations, the short way. Built from the lengths of the sum and the difference of the two quaternions, so that equal
/// rotations are exactly zero apart (the cosine form loses the last digits near zero).
fn angle_between(first: Quat, second: Quat) -> f32 {
	let (difference, sum) = ((first - second).length(), (first + second).length());
	4.0 * difference.min(sum).atan2(difference.max(sum))
}

#[cfg(test)]
mod tests {
	use glam::Vec3;

	use super::*;

	fn bone(x: f32, degrees: f32) -> BoneTransform {
		BoneTransform {
			position: Vec3::new(x, 0.0, 0.0),
			rotation: Quat::from_rotation_y(degrees.to_radians()),
			scale: Vec3::ONE,
		}
	}

	#[test]
	fn equal_poses_are_no_distance_apart() {
		let pose = [bone(1.0, 20.0), bone(2.0, 70.0)];
		assert_eq!(pose_distance(&pose, &pose), Some(0.0));
	}

	#[test]
	fn the_distance_adds_the_move_and_the_turn_of_each_bone() {
		let distance = pose_distance(&[bone(1.0, 0.0)], &[bone(1.5, 90.0)]).unwrap();
		assert!(
			(distance - (0.5 + std::f32::consts::FRAC_PI_2)).abs() < 1e-4,
			"{distance}"
		);
	}

	#[test]
	fn poses_of_different_bone_counts_have_no_distance() {
		assert_eq!(pose_distance(&[bone(0.0, 0.0)], &[]), None);
	}
}
