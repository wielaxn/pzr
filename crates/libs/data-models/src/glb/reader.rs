//! Binary glTF through the `gltf` crate, mapped into our plain types.

use gltf::animation::util::ReadOutputs;
use gltf::{Gltf, Mesh, Node};
use pz_skeleton::{BoneTrack, Clip, RotationKey, VectorKey};

use super::{GlbFile, GlbMesh, GlbSkin};
use crate::ModelError;

/// Ticks per second of the clips made from glTF animations (the rate of the game's own clip files; glTF times are seconds).
const CLIP_TICKS_PER_SECOND: u32 = 4800;

/// Reads a binary glTF file.
pub fn read_glb(bytes: &[u8]) -> Result<GlbFile, ModelError> {
	let gltf = Gltf::from_slice(bytes).map_err(|_| ModelError::Unsupported {
		what: "a glTF file the loader rejects",
	})?;
	let blob = gltf.blob.as_deref();
	let buffer_data = |buffer: gltf::Buffer<'_>| -> Option<&[u8]> {
		match buffer.source() {
			gltf::buffer::Source::Bin => blob,
			gltf::buffer::Source::Uri(_) => None,
		}
	};
	let mut file = GlbFile {
		node_count: gltf.nodes().len(),
		material_count: gltf.materials().len(),
		image_count: gltf.images().len(),
		..GlbFile::default()
	};
	for mesh in gltf.meshes() {
		file.meshes.push(read_mesh(&mesh, &buffer_data)?);
	}
	for skin in gltf.skins() {
		let reader = skin.reader(buffer_data);
		file.skins.push(GlbSkin {
			name: skin.name().unwrap_or_default().to_owned(),
			joints: skin.joints().map(|joint| node_name(&joint)).collect(),
			inverse_bind_matrices: reader
				.read_inverse_bind_matrices()
				.map(|matrices| matrices.map(flatten).collect())
				.unwrap_or_default(),
		});
	}
	for animation in gltf.animations() {
		file.clips.push(read_clip(&animation, &buffer_data)?);
	}
	Ok(file)
}

fn node_name(node: &Node) -> String {
	node.name()
		.map_or_else(|| format!("node{}", node.index()), str::to_owned)
}

fn flatten(matrix: [[f32; 4]; 4]) -> [f32; 16] {
	let mut out = [0.0; 16];
	for (column, values) in matrix.iter().enumerate() {
		out[column * 4..column * 4 + 4].copy_from_slice(values);
	}
	out
}

fn read_mesh<'s>(
	mesh: &Mesh<'_>,
	buffer_data: &(impl Fn(gltf::Buffer<'_>) -> Option<&'s [u8]> + Clone),
) -> Result<GlbMesh, ModelError> {
	let mut out = GlbMesh {
		name: mesh.name().unwrap_or_default().to_owned(),
		..GlbMesh::default()
	};
	for primitive in mesh.primitives() {
		out.primitive_count += 1;
		let reader = primitive.reader(buffer_data.clone());
		let first_vertex = out.positions.len() as u32;
		let positions = reader.read_positions().ok_or(ModelError::Unsupported {
			what: "a primitive without positions",
		})?;
		out.positions.extend(positions);
		if let Some(normals) = reader.read_normals() {
			out.normals.extend(normals);
		}
		if let Some(coords) = reader.read_tex_coords(0) {
			out.texture_coords.extend(coords.into_f32());
		}
		match reader.read_indices() {
			Some(indices) => out
				.indices
				.extend(indices.into_u32().map(|i| i + first_vertex)),
			None => out.indices.extend(first_vertex..out.positions.len() as u32),
		}
	}
	Ok(out)
}

/// The keys of one node while a clip is built.
#[derive(Default)]
struct NodeKeys {
	name: String,
	rotation: Vec<RotationKey>,
	scale: Vec<VectorKey>,
	position: Vec<VectorKey>,
}

fn read_clip<'s>(
	animation: &gltf::Animation<'_>,
	buffer_data: &(impl Fn(gltf::Buffer<'_>) -> Option<&'s [u8]> + Clone),
) -> Result<Clip, ModelError> {
	let mut nodes: Vec<(usize, NodeKeys)> = Vec::new();
	for channel in animation.channels() {
		let target = channel.target().node();
		let slot = match nodes.iter().position(|(index, _)| *index == target.index()) {
			Some(slot) => slot,
			None => {
				nodes.push((
					target.index(),
					NodeKeys {
						name: node_name(&target),
						..NodeKeys::default()
					},
				));
				nodes.len() - 1
			}
		};
		let keys = &mut nodes[slot].1;
		let reader = channel.reader(buffer_data.clone());
		let times: Vec<u32> = reader
			.read_inputs()
			.ok_or(ModelError::Unsupported {
				what: "an animation channel without times",
			})?
			.map(seconds_to_ticks)
			.collect();
		let outputs = reader.read_outputs().ok_or(ModelError::Unsupported {
			what: "an animation channel without values",
		})?;
		let cubic =
			channel.sampler().interpolation() == gltf::animation::Interpolation::CubicSpline;
		match outputs {
			ReadOutputs::Translations(values) => {
				keys.position = vector_keys(&times, values.collect(), cubic)
			}
			ReadOutputs::Scales(values) => {
				keys.scale = vector_keys(&times, values.collect(), cubic)
			}
			ReadOutputs::Rotations(values) => {
				keys.rotation = rotation_keys(&times, values.into_f32().collect(), cubic)
			}
			ReadOutputs::MorphTargetWeights(_) => {}
		}
	}
	Ok(build_clip(animation.name().unwrap_or_default(), nodes))
}

fn seconds_to_ticks(seconds: f32) -> u32 {
	(seconds * CLIP_TICKS_PER_SECOND as f32).round().max(0.0) as u32
}

/// The value of key `k`; a cubic spline stores an in-tangent, the value and an out-tangent for each key, and only the value is kept.
fn value_index(key: usize, cubic: bool) -> usize {
	if cubic { key * 3 + 1 } else { key }
}

fn vector_keys(times: &[u32], values: Vec<[f32; 3]>, cubic: bool) -> Vec<VectorKey> {
	times
		.iter()
		.enumerate()
		.filter_map(|(key, &tick)| {
			values
				.get(value_index(key, cubic))
				.map(|&value| VectorKey { tick, value })
		})
		.collect()
}

/// glTF rotations are `[x, y, z, w]` column-vector quaternions; the clip type stores the file order `[w, x, y, z]` of the DirectX files,
/// whose column-vector reading is the conjugate (`pz_skeleton::rotation_from_file_key`), so the conjugate is stored.
fn rotation_keys(times: &[u32], values: Vec<[f32; 4]>, cubic: bool) -> Vec<RotationKey> {
	times
		.iter()
		.enumerate()
		.filter_map(|(key, &tick)| {
			values.get(value_index(key, cubic)).map(|q| RotationKey {
				tick,
				value: [q[3], -q[0], -q[1], -q[2]],
			})
		})
		.collect()
}

fn build_clip(name: &str, nodes: Vec<(usize, NodeKeys)>) -> Clip {
	let mut clip = Clip {
		name: name.to_owned(),
		ticks_per_second: CLIP_TICKS_PER_SECOND,
		last_tick: 0,
		bones: Vec::with_capacity(nodes.len()),
		rotation_keys: Vec::new(),
		scale_keys: Vec::new(),
		position_keys: Vec::new(),
	};
	for (_, keys) in nodes {
		let rotation = push_range(&mut clip.rotation_keys, keys.rotation);
		let scale = push_range(&mut clip.scale_keys, keys.scale);
		let position = push_range(&mut clip.position_keys, keys.position);
		clip.bones.push(BoneTrack {
			bone: keys.name,
			rotation,
			scale,
			position,
		});
	}
	let last = |ticks: &mut dyn Iterator<Item = u32>| ticks.max().unwrap_or(0);
	clip.last_tick = last(&mut clip.rotation_keys.iter().map(|k| k.tick))
		.max(last(&mut clip.scale_keys.iter().map(|k| k.tick)))
		.max(last(&mut clip.position_keys.iter().map(|k| k.tick)));
	clip
}

fn push_range<K>(all: &mut Vec<K>, keys: Vec<K>) -> std::ops::Range<u32> {
	let start = all.len() as u32;
	all.extend(keys);
	start..all.len() as u32
}
