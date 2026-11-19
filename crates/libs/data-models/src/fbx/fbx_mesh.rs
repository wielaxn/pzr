use crate::types::SkinBone;

/// A mesh (geometry) of an FBX file, triangulated.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FbxMesh {
	/// The name of the mesh's node.
	pub name: String,
	/// The geometry's vertices (the control points the file lists).
	pub positions: Vec<[f32; 3]>,
	/// Triangle corner indices into `positions`, three per triangle.
	pub indices: Vec<u32>,
	/// The normal at each triangle corner (parallel to `indices`; empty when the file has none).
	pub corner_normals: Vec<[f32; 3]>,
	/// The first texture coordinate set at each triangle corner (parallel to `indices`; empty when the file has none).
	pub corner_texture_coords: Vec<[f32; 2]>,
	/// The skin: one entry per bone cluster. `offset` is the geometry-to-bone matrix, column by column (column-vector convention).
	pub skin_bones: Vec<SkinBone>,
	/// The matrix that carries the geometry's vertices into the scene (the node's own transform and those above it, as the file writes them; no unit or axis
	/// conversion), column-major; all zero when the mesh came from somewhere else.
	pub geometry_to_world: [f32; 16],
	/// The most bones that weigh on one vertex.
	pub max_influences: usize,
}
