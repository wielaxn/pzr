use glam::{Mat4, Vec3};

/// The heading of a bone (spec animation-clips AC19b): the angle `atan2(x, z)` of the horizontal part of the bone's reference axis (its local
/// minus z axis) in model space, from its model matrix. A turn that carries the model's +z axis toward +x adds to it.
pub fn heading(model: &Mat4) -> f32 {
	let axis = model.transform_vector3(Vec3::NEG_Z);
	axis.x.atan2(axis.z)
}

#[cfg(test)]
mod tests {
	use super::*;
	use glam::Quat;

	#[test]
	fn a_turn_toward_x_adds_to_the_heading() {
		let facing = Mat4::from_rotation_y(std::f32::consts::PI);
		assert!(heading(&facing).abs() < 1e-6);
		let turned = Mat4::from_quat(Quat::from_rotation_y(0.4)) * facing;
		assert!((heading(&turned) - 0.4).abs() < 1e-6);
	}

	#[test]
	fn the_heading_ignores_where_the_bone_is() {
		let at = Mat4::from_translation(Vec3::new(3.0, 5.0, -2.0))
			* Mat4::from_rotation_y(std::f32::consts::PI);
		assert!(heading(&at).abs() < 1e-6);
	}
}
