//! The values the questions of a request hand to each other.

use std::sync::Arc;

use pz_entities::Handoff;
use pz_render_shared::stopwatch::Lap;
use pz_render_shared::types::canvas::{Canvas, ExactPicture};

/// The exact picture of the camera in the window, and whether the held canvas holds exactly its sprites.
#[derive(Default)]
pub struct CheckOutcome(pub Option<(Arc<ExactPicture>, bool)>);

impl Handoff for CheckOutcome {
	fn clear(&mut self) {
		self.0 = None;
	}
}

/// A canvas drawn and the steps of drawing it.
pub type DrawnCanvas = (Canvas, Vec<Lap>);

macro_rules! canvas_handoff {
	($(#[$doc:meta])* $name:ident) => {
		$(#[$doc])*
		#[derive(Default)]
		pub struct $name(pub Option<DrawnCanvas>);

		impl Handoff for $name {
			fn clear(&mut self) {
				self.0 = None;
			}
		}
	};
}

canvas_handoff!(
	/// The held canvas made the picture of the camera by drawing the part that changed again.
	RedrawnCanvas
);
canvas_handoff!(
	/// A canvas larger than the window, which agrees with the exact picture there.
	LargerCanvas
);
canvas_handoff!(
	/// The canvas of the window itself.
	WindowCanvas
);
