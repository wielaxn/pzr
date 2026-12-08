//! What the host says a character looks like, as the renderer is told: the generated body texture and the meshes drawn with it, in drawing order.
//! Plain data; the host builds it from the assembly of the character's clothes, hair and beard (`spec/render/models-assembly.md` MA3 to MA8).

use std::sync::Arc;

use pz_assets::RgbaImage;

/// How a mesh follows the character's skeleton (MA4).
#[derive(Debug, Clone, PartialEq)]
pub enum MeshCarrier {
	/// A mesh skinned on the body's skeleton, with its own bone weights.
	Skinned,
	/// A static mesh carried by one bone: it follows that bone's pose and nothing else (glasses, caps, belts on the pelvis).
	Bone(String),
	/// A static mesh carried by one bone and moved by a fixed matrix first: an item held in a hand or attached to the body (held-items HI10, HI13). The
	/// matrix is column-major and takes the vertices as the model file stores them into the bone's space ([`super::held_matrix`]).
	PlacedOnBone {
		bone: String,
		placement: [f32; 16],
	},
}

/// How a mesh's texture is cut by the garments worn outside it: the pictures of the body parts it keeps, from the folder of mask pictures that cuts it
/// (CL3). A mesh with no cut is drawn with its texture as it is.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TextureCut {
	/// The folder of mask pictures below the install, `media/textures/...`.
	pub folder: String,
	/// The names of the mask pictures of the parts that stay visible (`Head`, `LeftArm`, ...); none keeps nothing.
	pub parts: Vec<String>,
}

/// One mesh to draw besides the body.
#[derive(Debug, Clone, PartialEq)]
pub struct LookMesh {
	/// The model name below `media/models_X`, as the item names it (lower case with forward slashes; a leading folder or `x:` prefix is allowed).
	pub model: String,
	/// The texture name below `media/textures`, without the extension; `None` when the item names none.
	pub texture: Option<String>,
	/// The tint the texture is multiplied by: the clothing tint, the hair colour or the beard colour (MM14).
	pub tint: [f32; 3],
	/// The hue shift, from -1 to 1; 0 for none (MM12, MM14).
	pub hue: f32,
	pub carrier: MeshCarrier,
	/// How the texture is cut by the garments worn outside the mesh; `None` draws the texture as it is.
	pub cut: Option<TextureCut>,
}

/// The look of one character.
#[derive(Debug, Clone, PartialEq)]
pub struct CharacterLook {
	/// The generated texture of the body mesh: skin, dirt, blood, cut to the parts the clothes leave visible, with the garments that have no mesh
	/// drawn on it (MM7, MM8b).
	pub body_texture: Arc<RgbaImage>,
	/// The meshes in drawing order, after the body (MA8).
	pub meshes: Vec<LookMesh>,
}
