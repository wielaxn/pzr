//! A character body the picture draws, before it has a pose.

use std::sync::Arc;

use crate::character_model::{BindPose, BodyFootprint, BodyPlacement, DressedMesh};
use crate::types::body_shadow::BodyShadow;

/// A character's meshes standing at a place of the world picture.
#[derive(Debug, Clone)]
pub struct BodyToDraw {
	/// The body mesh first, then the garments, beard and hair in drawing order (`spec/render/models-assembly.md` MA8).
	pub meshes: Arc<[DressedMesh]>,
	/// The skeleton of the body and where its bones stand in the bind pose: the pose of a character that has none.
	pub rest: Arc<BindPose>,
	pub placement: BodyPlacement,
	pub footprint: BodyFootprint,
	/// The tile the feet are on, for the footprint's tile and stencil number.
	pub own_tile: (i32, i32, i32),
	/// The shadow on the ground under the body; `None`: none is drawn (the character creation's preview).
	pub shadow: Option<BodyShadow>,
}
