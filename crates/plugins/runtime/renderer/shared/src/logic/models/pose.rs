//! The pose of a skinned mesh at one time of one clip: each vertex moved by the weighted joint matrices.

use super::glb::{Channel, IDENTITY, Mesh, Target};

type Matrix = [f32; 16];

/// The vertex positions of the mesh with the skeleton posed at `time` seconds of the clip named `clip` (a clip that does not exist, or
/// `None`, leaves every node at its rest transform). Times before the first key hold the first key, times after the last the last.
pub fn posed_positions(
	mesh: &Mesh,
	clip: Option<&str>,
	time: f32,
) -> Vec<[f32; 3]> {
	let Some(skin) = &mesh.skin else {
		return mesh.positions.clone();
	};
	let locals = local_transforms(mesh, clip, time);
	let joint_matrices: Vec<Matrix> = skin
		.joints
		.iter()
		.zip(&skin.inverse_bind)
		.map(|(&node, inverse)| multiply(&world_matrix(mesh, &locals, node), inverse))
		.collect();
	mesh.positions
		.iter()
		.enumerate()
		.map(|(vertex, position)| {
			skinned(position, &mesh.joints[vertex], &mesh.weights[vertex], &joint_matrices)
		})
		.collect()
}

fn skinned(
	position: &[f32; 3],
	joints: &[u16; 4],
	weights: &[f32; 4],
	matrices: &[Matrix],
) -> [f32; 3] {
	let mut sum = [0.0f32; 3];
	for (joint, weight) in joints.iter().zip(weights) {
		if *weight <= 0.0 {
			continue;
		}
		let moved = transform_point(
			&matrices.get(usize::from(*joint)).copied().unwrap_or(IDENTITY),
			position,
		);
		for axis in 0..3 {
			sum[axis] += weight * moved[axis];
		}
	}
	sum
}

/// Translation, rotation and scale of each node at the time.
fn local_transforms(
	mesh: &Mesh,
	clip: Option<&str>,
	time: f32,
) -> Vec<([f32; 3], [f32; 4], [f32; 3])> {
	let mut locals: Vec<_> =
		mesh.nodes.iter().map(|n| (n.translation, n.rotation, n.scale)).collect();
	let Some(clip) = clip.and_then(|name| mesh.clips.iter().find(|c| c.name == name)) else {
		return locals;
	};
	for channel in &clip.channels {
		let Some(local) = locals.get_mut(channel.node) else {
			continue;
		};
		let value = sample(channel, time);
		match channel.target {
			Target::Translation => local.0 = [value[0], value[1], value[2]],
			Target::Rotation => local.1 = normalised(value),
			Target::Scale => local.2 = [value[0], value[1], value[2]],
		}
	}
	locals
}

/// The channel's value at the time: held before the first key and after the last, between two keys held or blended.
fn sample(
	channel: &Channel,
	time: f32,
) -> [f32; 4] {
	let per_key = if channel.target == Target::Rotation {
		4
	} else {
		3
	};
	let key = |i: usize| {
		let mut v = [0.0, 0.0, 0.0, 1.0];
		v[..per_key].copy_from_slice(&channel.values[i * per_key..(i + 1) * per_key]);
		v
	};
	let last = channel.times.len().saturating_sub(1);
	if channel.times.is_empty() {
		return [0.0, 0.0, 0.0, 1.0];
	}
	if time <= channel.times[0] {
		return key(0);
	}
	if time >= channel.times[last] {
		return key(last);
	}
	let next = channel.times.iter().position(|&t| t > time).unwrap_or(last);
	let from = next - 1;
	if channel.holds {
		return key(from);
	}
	let span = channel.times[next] - channel.times[from];
	let share = (time - channel.times[from]) / span;
	let (a, b) = (key(from), key(next));
	let mut out = [0.0; 4];
	for i in 0..4 {
		out[i] = a[i] + (b[i] - a[i]) * share;
	}
	out
}

fn normalised(q: [f32; 4]) -> [f32; 4] {
	let length = q.iter().map(|v| v * v).sum::<f32>().sqrt();
	if length == 0.0 {
		return [0.0, 0.0, 0.0, 1.0];
	}
	[q[0] / length, q[1] / length, q[2] / length, q[3] / length]
}

fn world_matrix(
	mesh: &Mesh,
	locals: &[([f32; 3], [f32; 4], [f32; 3])],
	node: usize,
) -> Matrix {
	let (t, r, s) = locals[node];
	let own = compose(t, r, s);
	match mesh.nodes[node].parent {
		Some(parent) if parent != node => multiply(&world_matrix(mesh, locals, parent), &own),
		_ => own,
	}
}

/// Translation times rotation times scale, column-major.
fn compose(
	t: [f32; 3],
	q: [f32; 4],
	s: [f32; 3],
) -> Matrix {
	let [x, y, z, w] = q;
	let r = [
		[1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y - z * w), 2.0 * (x * z + y * w)],
		[2.0 * (x * y + z * w), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z - x * w)],
		[2.0 * (x * z - y * w), 2.0 * (y * z + x * w), 1.0 - 2.0 * (x * x + y * y)],
	];
	let mut m = IDENTITY;
	for row in 0..3 {
		for column in 0..3 {
			m[column * 4 + row] = r[row][column] * s[column];
		}
		m[12 + row] = t[row];
	}
	m
}

fn multiply(
	a: &Matrix,
	b: &Matrix,
) -> Matrix {
	let mut out = [0.0; 16];
	for column in 0..4 {
		for row in 0..4 {
			out[column * 4 + row] = (0..4).map(|k| a[k * 4 + row] * b[column * 4 + k]).sum();
		}
	}
	out
}

fn transform_point(
	m: &Matrix,
	p: &[f32; 3],
) -> [f32; 3] {
	let mut out = [0.0; 3];
	for (row, slot) in out.iter_mut().enumerate() {
		*slot = m[row] * p[0] + m[4 + row] * p[1] + m[8 + row] * p[2] + m[12 + row];
	}
	out
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn composing_a_pure_translation_moves_a_point_and_multiplying_by_identity_changes_nothing() {
		let m = compose([1.0, 2.0, 3.0], [0.0, 0.0, 0.0, 1.0], [1.0, 1.0, 1.0]);
		assert_eq!(transform_point(&m, &[0.5, 0.5, 0.5]), [1.5, 2.5, 3.5]);
		assert_eq!(multiply(&m, &IDENTITY), m);
	}

	#[test]
	fn a_quarter_turn_about_the_vertical_axis_takes_x_to_minus_z() {
		let half = std::f32::consts::FRAC_1_SQRT_2;
		let m = compose([0.0; 3], [0.0, half, 0.0, half], [1.0; 3]);
		let moved = transform_point(&m, &[1.0, 0.0, 0.0]);
		assert!((moved[0]).abs() < 1e-6 && (moved[2] + 1.0).abs() < 1e-6);
	}
}
