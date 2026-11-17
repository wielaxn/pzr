//! The shadow on the ground under a character body: what the 3D pass lays on the floor before the body.

use std::sync::Arc;

use pz_assets::RgbaImage;

use crate::character_model::ShadowReach;

/// A character's ground shadow: the soft disc's picture, how far its quad reaches and how dark its centre is.
#[derive(Debug, Clone)]
pub struct BodyShadow {
	/// The shadow picture of the install (black, with the disc in its alpha).
	pub texture: Arc<RgbaImage>,
	/// The quad's extents on the floor; the minimum until a pose widens it.
	pub reach: ShadowReach,
	/// The mean of the light colour of the character's square, 0 to 1: the shadow is as dark as the ground it lies on is lit.
	pub light: f32,
	/// The darkness of the centre, 0 to 1 (the character's alpha, the light and the rise above the floor are in it).
	pub strength: f32,
	/// How far the character stands above the floor of its square, in levels: the shadow stays on the floor.
	pub height_levels: f32,
}
