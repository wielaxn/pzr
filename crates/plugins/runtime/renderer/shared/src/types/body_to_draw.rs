//! A character body the picture draws, before it has a pose.

use std::sync::Arc;

use crate::character_model::{BodyFootprint, BodyModel, BodyPlacement};

/// A body model standing at a place of the world picture.
#[derive(Debug, Clone)]
pub struct BodyToDraw {
	pub model: Arc<BodyModel>,
	pub placement: BodyPlacement,
	pub footprint: BodyFootprint,
	/// The tile the feet are on, for the footprint's tile and stencil number.
	pub own_tile: (i32, i32, i32),
}
