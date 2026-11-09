use super::Matrix4;

/// The weights of one bone over the vertices of a mesh.
#[derive(Debug, Clone, PartialEq)]
pub struct SkinBone {
	/// The bone's name; the animation skeleton's bone of that name (ignoring case) moves the vertices.
	pub bone: String,
	/// The vertices this bone moves.
	pub vertices: Vec<u32>,
	/// The weight of the bone on each of those vertices (same length).
	pub weights: Vec<f32>,
	/// The offset matrix: the inverse of the bone's rest pose in mesh space, in the file's row-vector convention.
	pub offset: Matrix4,
}
