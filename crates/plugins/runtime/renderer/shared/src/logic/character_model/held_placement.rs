//! Where the model of a held or attached item sits on its bone: the item's own attachment point is put on the body's attachment point of the same
//! name (spec held-items HI10, models-formats MF12).
//!
//! An attachment is the matrix `translate(offset) * rotate * scale` of a model script's `attachment` block, the angles put together as `Rx * Ry * Rz` (a point turns about z first,
//! then y, then x: the order that puts the stock's axe on the back's right side and its belt hammer at the hip, by picture; the other orders of the three angles put them elsewhere). A model is attached by applying the
//! item's attachment inverted and then the body's attachment of that name on the bone's pose, so the grip point of the mesh lands on the hand.

use pz_skeleton::Mat4;

/// One `attachment` block of a model script: where a point of the model sits, in the model's own space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AttachmentPoint {
	pub offset: [f32; 3],
	/// The angles about x, y and z, in degrees.
	pub rotate: [f32; 3],
	pub scale: f32,
}

impl AttachmentPoint {
	/// The attachment that moves nothing.
	pub const NONE: AttachmentPoint = AttachmentPoint {
		offset: [0.0; 3],
		rotate: [0.0; 3],
		scale: 1.0,
	};

	/// MF12: `translate(offset) * Rx * Ry * Rz * scale`.
	pub fn matrix(self) -> Mat4 {
		let [x, y, z] = self.rotate.map(f32::to_radians);
		let rotation = Mat4::from_rotation_x(x) * Mat4::from_rotation_y(y) * Mat4::from_rotation_z(z);
		Mat4::from_translation(self.offset.into()) * rotation * Mat4::from_scale([self.scale; 3].into())
	}
}

/// The matrix that carries the vertices of a model, as its file stores them, into the space of the bone that holds it: the model script's own scale,
/// then the inverse of the model's attachment of the bone's name (when it has one), then the body's attachment of that name (when it has one).
pub fn held_matrix(
	model_scale: f32,
	item_attachment: Option<AttachmentPoint>,
	body_attachment: Option<AttachmentPoint>,
) -> Mat4 {
	let on_body = body_attachment.map_or(Mat4::IDENTITY, AttachmentPoint::matrix);
	let from_grip = item_attachment.map_or(Mat4::IDENTITY, |point| point.matrix().inverse());
	on_body * from_grip * Mat4::from_scale([model_scale; 3].into())
}

#[cfg(test)]
mod tests {
	use super::*;

	fn moved(matrix: Mat4, point: [f32; 3]) -> [f32; 3] {
		matrix.transform_point3(point.into()).to_array()
	}

	fn near(a: [f32; 3], b: [f32; 3]) -> bool {
		a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-5)
	}

	#[test]
	fn a_model_with_no_attachments_is_only_scaled() {
		let matrix = held_matrix(0.4, None, None);
		assert!(near(moved(matrix, [1.0, 2.0, 3.0]), [0.4, 0.8, 1.2]));
	}

	#[test]
	fn the_items_grip_point_lands_on_the_bodys_attachment_point() {
		let grip = AttachmentPoint {
			offset: [0.0, 0.25, 0.0],
			rotate: [0.0; 3],
			scale: 1.0,
		};
		let body = AttachmentPoint {
			offset: [-0.5, 0.0, 0.0],
			..AttachmentPoint::NONE
		};
		let matrix = held_matrix(1.0, Some(grip), Some(body));
		assert!(near(moved(matrix, grip.offset), body.offset));
	}

	#[test]
	fn the_grip_point_of_a_turned_attachment_lands_on_the_body_point_too() {
		let grip = AttachmentPoint {
			offset: [0.1, 0.2, -0.3],
			rotate: [10.0, 20.0, 30.0],
			scale: 1.0,
		};
		let matrix = held_matrix(1.0, Some(grip), None);
		assert!(near(moved(matrix, grip.offset), [0.0; 3]));
	}

	#[test]
	fn a_point_turns_about_z_first_then_y_then_x() {
		let turned = AttachmentPoint {
			rotate: [90.0, 0.0, 90.0],
			..AttachmentPoint::NONE
		};
		// about z first: +y goes to -x; the turn about x leaves x where it is
		assert!(near(moved(turned.matrix(), [0.0, 1.0, 0.0]), [-1.0, 0.0, 0.0]));
	}
}
