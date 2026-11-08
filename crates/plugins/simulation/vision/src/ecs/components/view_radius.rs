//! How far from the viewer the flags are worked out.

use crate::logic::client::DEFAULT_VIEW_RADIUS_SQUARES;

/// Squares each way from the viewer's square that the could-see and can-see flags cover.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ViewRadius(pub i32);

impl Default for ViewRadius {
	fn default() -> ViewRadius {
		ViewRadius(DEFAULT_VIEW_RADIUS_SQUARES)
	}
}
