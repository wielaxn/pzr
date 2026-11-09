use super::{FbxAnimationStack, FbxMesh, FbxNodeCounts};

/// What an FBX file (binary or ASCII) holds, read through ufbx (spec models-formats MF5).
///
/// The units and axes are the file's own; nothing is converted (how the game converts them is open, question R-fbxunits).
#[derive(Debug, Clone, PartialEq)]
pub struct FbxFile {
	/// True for an ASCII file.
	pub ascii: bool,
	/// The format version as a number (7400 for 7.4).
	pub version: u32,
	/// The file's unit scale factor: centimetres per unit.
	pub unit_scale_factor: f64,
	/// The up axis as the file writes it: 0 for x, 1 for y, 2 for z.
	pub up_axis: u32,
	/// The front axis as the file writes it: 0 for x, 1 for y, 2 for z.
	pub front_axis: u32,
	/// The meshes.
	pub meshes: Vec<FbxMesh>,
	/// Node counts by kind.
	pub nodes: FbxNodeCounts,
	/// The animation takes.
	pub animation_stacks: Vec<FbxAnimationStack>,
}
