/// How many nodes of each kind a file has (the root node is not counted).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FbxNodeCounts {
	/// Nodes that carry a mesh.
	pub meshes: usize,
	/// Bone nodes (`LimbNode`).
	pub bones: usize,
	/// Empty nodes (`Null`), and nodes with no attribute.
	pub empties: usize,
	/// Light nodes.
	pub lights: usize,
	/// Camera nodes.
	pub cameras: usize,
}
