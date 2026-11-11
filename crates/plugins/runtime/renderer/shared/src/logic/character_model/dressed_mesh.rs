//! A mesh of a character that is ready to draw, and the same with the palette of the pose it is drawn in.

use std::sync::Arc;

use super::body_model::BodyModel;
use super::palette::SkinPalette;

/// A mesh of a character with the colour factors it is drawn with (the body is the first mesh of a character, with no tint and no hue).
#[derive(Debug, Clone)]
pub struct DressedMesh {
	pub model: Arc<BodyModel>,
	/// The factors the texture is multiplied by, red, green and blue (MM14 `TintColour`).
	pub tint: [f32; 3],
	/// The hue shift, from -1 to 1; 0 for none (MM14 `HueChange`).
	pub hue: f32,
}

/// A mesh with the skin palette of the pose of its character (the skeleton is shared, so are the poses; each mesh has its own bone list, so its own
/// palette).
#[derive(Debug, Clone)]
pub struct PosedMesh {
	pub model: Arc<BodyModel>,
	pub palette: Arc<SkinPalette>,
	pub tint: [f32; 3],
	pub hue: f32,
}

/// The tint of a mesh that is not tinted.
pub const NO_TINT: [f32; 3] = [1.0; 3];
/// The hue shift of a mesh that has none.
pub const NO_HUE: f32 = 0.0;

impl DressedMesh {
	/// The plain body: no tint, no hue.
	pub fn plain(model: Arc<BodyModel>) -> DressedMesh {
		DressedMesh {
			model,
			tint: NO_TINT,
			hue: NO_HUE,
		}
	}
}
