use super::Skin;

/// A mesh of a DirectX text file.
///
/// Faces are triangles in every stock file; a mod's polygon with more corners is split into a fan.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Mesh {
	/// The mesh's name (may be empty).
	pub name: String,
	/// The index of the frame the mesh hangs under, `None` for a mesh at the top of the file.
	pub frame: Option<usize>,
	/// Vertex positions.
	pub positions: Vec<[f32; 3]>,
	/// Triangle corner indices into the vertex lists, three per triangle.
	pub indices: Vec<u32>,
	/// How many faces the file lists (polygons before the split into triangles).
	pub face_count: u32,
	/// Vertex normals; empty when the file has none.
	pub normals: Vec<[f32; 3]>,
	/// Texture coordinates of the first set; empty when the file has none.
	pub texture_coords: Vec<[f32; 2]>,
	/// How many sets of texture coordinates the file lists.
	pub texture_coord_sets: u32,
	/// For each face, the index of its material in `material_names`.
	pub face_materials: Vec<u32>,
	/// The names of the materials the mesh uses (look them up in [`super::XFile::materials`]).
	pub material_names: Vec<String>,
	/// The skin, present for a skinned mesh.
	pub skin: Option<Skin>,
}

impl Mesh {
	/// The number of triangles.
	pub fn triangle_count(&self) -> usize {
		self.indices.len() / 3
	}

	/// The smallest box that holds every vertex, `None` for a mesh without vertices.
	pub fn bounds(&self) -> Option<([f32; 3], [f32; 3])> {
		let first = *self.positions.first()?;
		let mut low = first;
		let mut high = first;
		for p in &self.positions {
			for axis in 0..3 {
				low[axis] = low[axis].min(p[axis]);
				high[axis] = high[axis].max(p[axis]);
			}
		}
		Some((low, high))
	}
}
