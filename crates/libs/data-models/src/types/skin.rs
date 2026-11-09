use super::SkinBone;

/// The most influences the game keeps on one vertex (spec models-formats MF4).
pub const MAX_INFLUENCES_PER_VERTEX: usize = 4;

/// The skin of a mesh: how its vertices follow the bones.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Skin {
	/// The largest number of bones per vertex that the file's header declares.
	pub declared_max_influences: u32,
	/// The bone count the file's header declares.
	pub declared_bone_count: u32,
	/// One entry per bone, in the file's order.
	pub bones: Vec<SkinBone>,
}

/// The influences of every vertex after the limit of four strongest: bone slots and weights, four per vertex.
///
/// A vertex with fewer than four bones has weight 0 in the spare slots (bone slot 0).
#[derive(Debug, Clone, PartialEq)]
pub struct LimitedInfluences {
	/// For each vertex, the indices into [`Skin::bones`] of its influences, strongest first.
	pub bones: Vec<[u16; MAX_INFLUENCES_PER_VERTEX]>,
	/// For each vertex, the matching weights, renormalised so that they add up to 1 (all 0 for a vertex no bone moves).
	pub weights: Vec<[f32; MAX_INFLUENCES_PER_VERTEX]>,
}

impl Skin {
	/// How many bones weigh on each vertex in the file, for `vertex_count` vertices.
	pub fn influence_counts(&self, vertex_count: usize) -> Vec<u32> {
		let mut counts = vec![0u32; vertex_count];
		for bone in &self.bones {
			for &vertex in &bone.vertices {
				if let Some(count) = counts.get_mut(vertex as usize) {
					*count += 1;
				}
			}
		}
		counts
	}

	/// The largest number of bones that weigh on one vertex in the file.
	pub fn max_influences(&self, vertex_count: usize) -> u32 {
		self.influence_counts(vertex_count)
			.into_iter()
			.max()
			.unwrap_or(0)
	}

	/// Keeps the four strongest influences of every vertex and renormalises them (spec models-formats MF4). A tie keeps the bone
	/// that comes first in the file.
	pub fn limit_influences(&self, vertex_count: usize) -> LimitedInfluences {
		let mut slots = vec![[(0u16, 0.0f32); MAX_INFLUENCES_PER_VERTEX]; vertex_count];
		for (bone_index, bone) in self.bones.iter().enumerate() {
			for (&vertex, &weight) in bone.vertices.iter().zip(&bone.weights) {
				if let Some(vertex_slots) = slots.get_mut(vertex as usize) {
					offer_influence(vertex_slots, bone_index as u16, weight);
				}
			}
		}
		let mut limited = LimitedInfluences {
			bones: Vec::with_capacity(vertex_count),
			weights: Vec::with_capacity(vertex_count),
		};
		for mut vertex_slots in slots {
			vertex_slots.sort_by(|a, b| b.1.total_cmp(&a.1));
			let total: f32 = vertex_slots.iter().map(|s| s.1).sum();
			let scale = if total > 0.0 { 1.0 / total } else { 0.0 };
			limited.bones.push(vertex_slots.map(|s| s.0));
			limited.weights.push(vertex_slots.map(|s| s.1 * scale));
		}
		limited
	}
}

/// Puts an influence into the four slots of a vertex when it is stronger than the weakest one.
fn offer_influence(slots: &mut [(u16, f32); MAX_INFLUENCES_PER_VERTEX], bone: u16, weight: f32) {
	let weakest = slots
		.iter()
		.enumerate()
		.min_by(|a, b| a.1.1.total_cmp(&b.1.1))
		.map(|(i, _)| i)
		.unwrap_or(0);
	if weight > slots[weakest].1 {
		slots[weakest] = (bone, weight);
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::types::IDENTITY_MATRIX;

	fn bone(name: &str, vertices: &[u32], weights: &[f32]) -> SkinBone {
		SkinBone {
			bone: name.to_owned(),
			vertices: vertices.to_vec(),
			weights: weights.to_vec(),
			offset: IDENTITY_MATRIX,
		}
	}

	#[test]
	fn five_influences_keep_the_four_strongest_and_renormalise() {
		let skin = Skin {
			bones: vec![
				bone("a", &[0], &[0.1]),
				bone("b", &[0], &[0.3]),
				bone("c", &[0], &[0.2]),
				bone("d", &[0], &[0.25]),
				bone("e", &[0], &[0.15]),
			],
			..Skin::default()
		};
		let limited = skin.limit_influences(1);
		assert_eq!(limited.bones[0], [1, 3, 2, 4]);
		let sum: f32 = limited.weights[0].iter().sum();
		assert!((sum - 1.0).abs() < 1e-6);
		assert!((limited.weights[0][0] - 0.3 / 0.9).abs() < 1e-6);
		assert_eq!(skin.max_influences(1), 5);
	}

	#[test]
	fn a_vertex_no_bone_moves_has_no_weight() {
		let skin = Skin {
			bones: vec![bone("a", &[1], &[1.0])],
			..Skin::default()
		};
		let limited = skin.limit_influences(2);
		assert_eq!(limited.weights[0], [0.0; 4]);
		assert_eq!(limited.weights[1][0], 1.0);
	}
}
