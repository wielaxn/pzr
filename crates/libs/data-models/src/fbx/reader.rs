//! FBX through the `ufbx` crate (the C library ufbx), mapped into our plain types.

use super::{FbxAnimationStack, FbxFile, FbxMesh, FbxNodeCounts};
use crate::ModelError;
use crate::types::SkinBone;

const CENTIMETRES_PER_METRE: f64 = 100.0;

/// Reads an FBX file (binary or ASCII, versions 7.2 to 7.5 in the stock install).
pub fn read_fbx(bytes: &[u8]) -> Result<FbxFile, ModelError> {
	let options = ufbx::LoadOpts {
		ignore_embedded: true,
		..ufbx::LoadOpts::default()
	};
	let scene = ufbx::load_memory(bytes, options).map_err(|_| ModelError::Unsupported {
		what: "an FBX file ufbx rejects",
	})?;
	let axes = scene.settings.axes;
	Ok(FbxFile {
		ascii: scene.metadata.ascii,
		version: scene.metadata.version,
		unit_scale_factor: scene.settings.unit_meters * CENTIMETRES_PER_METRE,
		up_axis: axis_number(axes.up),
		front_axis: axis_number(axes.front),
		meshes: scene
			.nodes
			.iter()
			.filter_map(|node| {
				node.mesh.as_ref().map(|mesh| {
					let mut read = read_mesh(node.element.name.as_ref(), mesh);
					read.geometry_to_world = matrix_columns(&node.geometry_to_world);
					read
				})
			})
			.collect(),
		nodes: count_nodes(&scene),
		animation_stacks: scene
			.anim_stacks
			.iter()
			.map(|stack| read_stack(stack))
			.collect(),
	})
}

fn axis_number(axis: ufbx::CoordinateAxis) -> u32 {
	use ufbx::CoordinateAxis::*;
	match axis {
		PositiveX | NegativeX => 0,
		PositiveY | NegativeY => 1,
		PositiveZ | NegativeZ => 2,
		Unknown => 3,
	}
}

fn count_nodes(scene: &ufbx::Scene) -> FbxNodeCounts {
	let mut counts = FbxNodeCounts::default();
	for node in scene.nodes.iter().filter(|node| !node.is_root) {
		match node.attrib_type {
			ufbx::ElementType::Mesh => counts.meshes += 1,
			ufbx::ElementType::Bone => counts.bones += 1,
			ufbx::ElementType::Light => counts.lights += 1,
			ufbx::ElementType::Camera => counts.cameras += 1,
			_ => counts.empties += 1,
		}
	}
	counts
}

fn read_stack(stack: &ufbx::AnimStack) -> FbxAnimationStack {
	let name = stack.element.name.as_ref().to_owned();
	let clip_name = name.rsplit('|').next().unwrap_or("").trim().to_owned();
	FbxAnimationStack {
		name,
		clip_name,
		seconds: (stack.time_begin, stack.time_end),
	}
}

fn read_mesh(name: &str, mesh: &ufbx::Mesh) -> FbxMesh {
	let mut out = FbxMesh {
		name: name.to_owned(),
		positions: mesh
			.vertices
			.iter()
			.map(|v| [v.x as f32, v.y as f32, v.z as f32])
			.collect(),
		..FbxMesh::default()
	};
	let mut corners = vec![0u32; mesh.max_face_triangles.max(1) * 3];
	for face in mesh.faces.iter() {
		let triangles = mesh.triangulate_face(&mut corners, *face) as usize;
		for &corner in &corners[..triangles * 3] {
			push_corner(&mut out, mesh, corner as usize);
		}
	}
	read_skin(&mut out, mesh);
	out.max_influences = most_clusters_on_a_vertex(&out);
	out
}

fn push_corner(out: &mut FbxMesh, mesh: &ufbx::Mesh, corner: usize) {
	out.indices.push(mesh.vertex_indices[corner]);
	if mesh.vertex_normal.exists {
		let n = mesh.vertex_normal.values[mesh.vertex_normal.indices[corner] as usize];
		out.corner_normals
			.push([n.x as f32, n.y as f32, n.z as f32]);
	}
	if mesh.vertex_uv.exists {
		let uv = mesh.vertex_uv.values[mesh.vertex_uv.indices[corner] as usize];
		out.corner_texture_coords.push([uv.x as f32, uv.y as f32]);
	}
}

fn read_skin(out: &mut FbxMesh, mesh: &ufbx::Mesh) {
	for deformer in mesh.skin_deformers.iter() {
		for cluster in deformer.clusters.iter() {
			let bone = cluster
				.bone_node
				.as_ref()
				.map(|node| node.element.name.as_ref().to_owned())
				.unwrap_or_default();
			out.skin_bones.push(SkinBone {
				bone,
				vertices: cluster.vertices.to_vec(),
				weights: cluster.weights.iter().map(|&w| w as f32).collect(),
				offset: matrix_columns(&cluster.geometry_to_bone),
			});
		}
	}
}

/// The most clusters (bones) whose vertex list holds one vertex, counted from the clusters as the file lists them.
fn most_clusters_on_a_vertex(mesh: &FbxMesh) -> usize {
	let mut per_vertex = vec![0usize; mesh.positions.len()];
	for bone in &mesh.skin_bones {
		for &vertex in &bone.vertices {
			if let Some(count) = per_vertex.get_mut(vertex as usize) {
				*count += 1;
			}
		}
	}
	per_vertex.into_iter().max().unwrap_or(0)
}

fn matrix_columns(m: &ufbx::Matrix) -> [f32; 16] {
	[
		m.m00, m.m10, m.m20, 0.0, m.m01, m.m11, m.m21, 0.0, m.m02, m.m12, m.m22, 0.0, m.m03, m.m13,
		m.m23, 1.0,
	]
	.map(|v| v as f32)
}
