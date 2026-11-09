//! The stock body as the renderer draws it.

use pz_assets::RgbaImage;

/// Which body a character has (`models-assembly.md` MA1: the model script `MaleBody` or `FemaleBody`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BodySex {
	Male,
	Female,
}

/// One vertex of a skinned mesh: the four strongest bone influences (`models-formats.md` MF4), bone numbers counting the mesh's own bone list.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ModelVertex {
	pub position: [f32; 3],
	pub normal: [f32; 3],
	pub uv: [f32; 2],
	pub bones: [u32; 4],
	pub weights: [f32; 4],
}

/// A skinned body mesh with its skin texture and the offsets that turn a pose into its skin palette.
#[derive(Debug, Clone)]
pub struct BodyModel {
	pub sex: BodySex,
	pub vertices: Vec<ModelVertex>,
	/// Three corners per triangle, in the file's order.
	pub indices: Vec<u32>,
	/// The skin texture as it is stored: no clothes, dirt or blood (`models-materials.md` MM1; the texture composer is a later task).
	pub texture: RgbaImage,
	/// The mesh's bones by name, in the order the palette holds them.
	pub bone_names: Vec<String>,
	/// The offset matrix of each bone (column-major): the inverse of its rest pose in mesh space.
	pub bone_offsets: Vec<[f32; 16]>,
}

impl BodyModel {
	/// The lowest and highest points of the mesh as stored.
	pub fn bounds(&self) -> ([f32; 3], [f32; 3]) {
		let mut low = [f32::MAX; 3];
		let mut high = [f32::MIN; 3];
		for vertex in &self.vertices {
			for axis in 0..3 {
				low[axis] = low[axis].min(vertex.position[axis]);
				high[axis] = high[axis].max(vertex.position[axis]);
			}
		}
		(low, high)
	}

	/// How many triangles the mesh has.
	pub fn triangle_count(&self) -> usize {
		self.indices.len() / 3
	}
}
