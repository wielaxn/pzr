/// A glTF mesh with all its primitives joined into one list.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GlbMesh {
	/// The mesh's name (empty when the file gives none).
	pub name: String,
	/// How many primitives were joined.
	pub primitive_count: usize,
	/// Vertex positions.
	pub positions: Vec<[f32; 3]>,
	/// Vertex normals (empty when a primitive has none).
	pub normals: Vec<[f32; 3]>,
	/// Texture coordinates of the first set (empty when a primitive has none).
	pub texture_coords: Vec<[f32; 2]>,
	/// Triangle corner indices, three per triangle, into the joined vertex lists.
	pub indices: Vec<u32>,
}
