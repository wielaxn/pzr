//! What an item type shows when it lies on a floor: the mesh and texture of its model and how the model sits on the ground.

/// The `world` attachment of a model: where and how the model lies on the ground (the offset in the model's own units, the turn in degrees
/// about x, y and z).
#[derive(Debug, Clone, PartialEq)]
pub struct WorldAttachment {
	pub offset: [f32; 3],
	pub rotate_degrees: [f32; 3],
}

/// The model an item shows on the floor.
#[derive(Debug, Clone, PartialEq)]
pub struct ItemLook {
	/// The mesh path below the models folder, without extension (`WorldItems/PaperWork`).
	pub mesh: String,
	/// The texture path below the textures folder, without extension; none when the model names none.
	pub texture: Option<String>,
	/// The model script's scale (1 when it gives none).
	pub scale: f32,
	pub world_attachment: Option<WorldAttachment>,
	/// The item is a weapon, which lies on the floor on a flat side where other items stand as their model stands.
	pub lies_flat: bool,
}
