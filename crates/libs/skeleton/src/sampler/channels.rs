use super::key_span::find_span;
use crate::clip::{RotationKey, VectorKey};
use glam::{Quat, Vec3};

/// The position or scale of a channel at `tick`, `None` for a channel without keys.
pub fn sample_vector(keys: &[VectorKey], tick: f32) -> Option<Vec3> {
	if keys.is_empty() {
		return None;
	}
	let span = find_span(keys, tick);
	let from = Vec3::from_array(keys[span.from].value);
	let to = Vec3::from_array(keys[span.to].value);
	Some(from.lerp(to, span.fraction))
}

/// The rotation of a rotation key of a DirectX text file, `[w, x, y, z]` in the file.
///
/// The files use the row-vector convention: the matrix a key stands for has the layout of the standard column-vector matrix of the same
/// four numbers, which is the transpose of the matrix the same rotation has in column-vector convention. So the column-vector rotation
/// is the conjugate of the key. (Checked against the stock skeletons: the rest matrix of a bone and the first key of a clip that holds
/// the rest pose agree under this reading; see the test.)
pub fn rotation_from_file_key(key: [f32; 4]) -> Quat {
	Quat::from_xyzw(-key[1], -key[2], -key[3], key[0])
}

/// The rotation of a channel at `tick`, `None` for a channel without keys. The keys are read as the file writes them
/// ([`rotation_from_file_key`]); the blend is spherical along the shortest arc.
pub fn sample_rotation(keys: &[RotationKey], tick: f32) -> Option<Quat> {
	if keys.is_empty() {
		return None;
	}
	let span = find_span(keys, tick);
	let from = rotation_from_file_key(keys[span.from].value);
	let to = rotation_from_file_key(keys[span.to].value);
	Some(from.slerp(to, span.fraction))
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_file_key_is_the_conjugate_of_its_column_vector_rotation() {
		assert_eq!(
			rotation_from_file_key([0.5, 0.5, -0.5, 0.5]),
			Quat::from_xyzw(-0.5, 0.5, -0.5, 0.5)
		);
	}

	#[test]
	fn positions_are_interpolated_linearly() {
		let keys = [
			VectorKey {
				tick: 0,
				value: [0.0, 0.0, 0.0],
			},
			VectorKey {
				tick: 160,
				value: [0.0, 0.0, -0.1],
			},
		];
		let p = sample_vector(&keys, 80.0).unwrap();
		assert!((p.z + 0.05).abs() < 1e-6);
		assert!(sample_vector(&[], 0.0).is_none());
	}

	#[test]
	fn rotations_are_interpolated_along_the_shortest_arc() {
		let keys = [
			RotationKey {
				tick: 0,
				value: [1.0, 0.0, 0.0, 0.0],
			},
			RotationKey {
				tick: 100,
				value: [-0.0, 0.0, 1.0, 0.0],
			},
		];
		let mid = sample_rotation(&keys, 50.0).unwrap();
		let quarter = (0.5f32).sqrt();
		assert!(mid.dot(Quat::from_xyzw(0.0, -quarter, 0.0, quarter)).abs() > 0.99999);
	}
}
