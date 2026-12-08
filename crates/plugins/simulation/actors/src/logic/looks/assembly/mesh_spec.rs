//! One mesh of a character and one texture layer, as the assembly describes them. spec: render.models.assembly.001 MA4, MA6, MA7.

use super::layer_coverage::LayerCoverage;
use crate::logic::looks::dressing::colour::Tint;

/// What a mesh is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeshRole {
	/// A wound, bandage or tattoo that has a mesh (MA6).
	BodyVisual,
	Clothing,
	Beard,
	Hair,
}

/// How a mesh follows the skeleton (MA4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Attachment {
	/// A skinned mesh that shares the body's skeleton.
	Skinned,
	/// A static mesh that is carried by one bone.
	Bone(String),
}

/// One mesh to draw.
#[derive(Debug, Clone, PartialEq)]
pub struct MeshSpec {
	pub role: MeshRole,
	/// The model name, lower case with forward slashes, below `media/models_X` and without an extension.
	pub model: String,
	/// The texture name below `media/textures`, as the file wrote it; `None` when the item has none.
	pub texture: Option<String>,
	/// The tint the mesh is multiplied by (the clothing tint, the hair or beard colour).
	pub tint: Tint,
	/// The hue shift of a garment, from -1 to 1 (0 for none).
	pub hue: f32,
	/// The shader name when the item gives one; none means the default character shader (MM4).
	pub shader: Option<String>,
	pub attachment: Attachment,
	/// The clothing item file the mesh comes from; empty for hair and beard.
	pub item_name: String,
	/// How the mesh's texture is cut by the garments worn outside it (CL3); hair, beard and body visuals are never cut.
	pub coverage: LayerCoverage,
}

/// A clothing item without a mesh: its picture is drawn into the body's generated texture (MM8b).
#[derive(Debug, Clone, PartialEq)]
pub struct TextureLayer {
	pub texture: Option<String>,
	pub tint: Tint,
	pub hue: f32,
	pub decal: Option<String>,
	pub item_name: String,
	/// The body location of the item, as the Lua names it (`base:shirt`).
	pub location: String,
	/// The parts of the body the picture is drawn through (MM24).
	pub coverage: LayerCoverage,
}
