use super::{TextAnimation, TextBone, VertexElement};
use crate::types::Matrix4;

/// A model of the game's own text format (`media/models/*.txt`, spec models-formats MF7).
///
/// Per-vertex lists are empty when the file's layout does not carry that element.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TextModel {
	/// True for a skinned file (`Project Zomboid Animated Mesh`), false for a static one (`Project Zomboid Mesh`).
	pub skinned: bool,
	/// The model name the file writes.
	pub name: String,
	/// The size of a vertex in bytes as the header writes it (76 even when the file lists three elements).
	pub declared_stride_bytes: u32,
	/// The vertex layout in the order of the vertex lines.
	pub elements: Vec<VertexElement>,
	/// Vertex positions.
	pub positions: Vec<[f32; 3]>,
	/// Vertex normals.
	pub normals: Vec<[f32; 3]>,
	/// Vertex tangents.
	pub tangents: Vec<[f32; 3]>,
	/// Texture coordinates.
	pub texture_coords: Vec<[f32; 2]>,
	/// Bone weights, four per vertex.
	pub blend_weights: Vec<[f32; 4]>,
	/// Bone indices, four per vertex.
	pub blend_indices: Vec<[u32; 4]>,
	/// Triangle corner indices, three per triangle.
	pub indices: Vec<u32>,
	/// The bones of a skinned file.
	pub bones: Vec<TextBone>,
	/// The bind pose of each bone (rows as written).
	pub bind_poses: Vec<Matrix4>,
	/// The inverse bind pose of each bone.
	pub inverse_bind_poses: Vec<Matrix4>,
	/// The skin offset matrix of each bone, when the file has them.
	pub skin_offsets: Vec<Matrix4>,
	/// The animations stored in the file, when it has any.
	pub animations: Vec<TextAnimation>,
}

impl TextModel {
	/// The number of vertices.
	pub fn vertex_count(&self) -> usize {
		self.positions.len()
	}

	/// The number of triangles.
	pub fn triangle_count(&self) -> usize {
		self.indices.len() / 3
	}
}
