use super::{GlbMesh, GlbSkin};
use pz_skeleton::Clip;

/// What a binary glTF file holds (spec models-formats MF6): meshes, skins and animations are taken as they are.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GlbFile {
	/// The meshes.
	pub meshes: Vec<GlbMesh>,
	/// The skins.
	pub skins: Vec<GlbSkin>,
	/// The animations as clips: one bone track per animated node, named by the node.
	pub clips: Vec<Clip>,
	/// The number of nodes.
	pub node_count: usize,
	/// The number of materials.
	pub material_count: usize,
	/// The number of images.
	pub image_count: usize,
}
