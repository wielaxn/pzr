//! A character body with the skin palette it is drawn with.

use std::sync::Arc;

use crate::character_model::{BodyFootprint, BodyModel, BodyPlacement, SkinPalette};

/// A body ready for the 3D pass: the model, where it stands, the palette of its pose and the signature of all of that.
#[derive(Debug, Clone)]
pub struct PosedBody {
	pub model: Arc<BodyModel>,
	pub placement: BodyPlacement,
	pub footprint: BodyFootprint,
	pub palette: Arc<SkinPalette>,
	pub own_tile: (i32, i32, i32),
	/// Equal for two bodies that are drawn the same (`character_model::footprint`).
	pub signature: u64,
}
