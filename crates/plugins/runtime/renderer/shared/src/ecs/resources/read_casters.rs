//! What blocks sight around the last picture planned: the host casts the vision polygon of each pass from it.

use std::sync::Arc;

use crate::types::vision_casters::VisionCasters;

/// The casters the last plan read; `None` when that picture drew no polygon (no character, or the polygon switched off).
#[derive(Debug, Default)]
pub struct ReadCasters(pub Option<Arc<VisionCasters>>);
