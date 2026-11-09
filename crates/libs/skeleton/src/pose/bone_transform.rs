use glam::{Mat4, Quat, Vec3};

/// A bone's local transform: a position, a rotation and a scale, relative to the bone's parent.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoneTransform {
	/// The bone's place in its parent's space.
	pub position: Vec3,
	/// The bone's rotation.
	pub rotation: Quat,
	/// The bone's scale.
	pub scale: Vec3,
}

impl BoneTransform {
	/// No move, no turn, no scale.
	pub const IDENTITY: Self = Self {
		position: Vec3::ZERO,
		rotation: Quat::IDENTITY,
		scale: Vec3::ONE,
	};

	/// The matrix of the transform (scale first, then rotation, then position).
	pub fn to_matrix(&self) -> Mat4 {
		Mat4::from_scale_rotation_translation(self.scale, self.rotation, self.position)
	}

	/// The transform a matrix stands for (a matrix without shear).
	pub fn from_matrix(matrix: Mat4) -> Self {
		let (scale, rotation, position) = matrix.to_scale_rotation_translation();
		Self {
			position,
			rotation,
			scale,
		}
	}
}
