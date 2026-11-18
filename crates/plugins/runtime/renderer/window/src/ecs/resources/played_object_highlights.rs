//! The objects of the game on screen that scripts hold highlighted, as the game last said.

use std::sync::Arc;

use pz_render_shared::world::ObjectHighlight;

/// The highlights the pictures of the game draw, and a number that changes when they do (the scene asks for a new picture then).
#[derive(Debug, Default)]
pub struct PlayedObjectHighlights {
	highlights: Arc<Vec<ObjectHighlight>>,
	revision: u64,
}

impl PlayedObjectHighlights {
	/// Takes the game's list; a list equal to the one held changes nothing.
	pub fn set(
		&mut self,
		highlights: Vec<ObjectHighlight>,
	) {
		if *self.highlights != highlights {
			self.highlights = Arc::new(highlights);
			self.revision += 1;
		}
	}

	/// The highlights, shared with the scene thread.
	pub fn highlights(&self) -> Arc<Vec<ObjectHighlight>> {
		self.highlights.clone()
	}

	/// Changes each time the list does.
	pub fn revision(&self) -> u64 {
		self.revision
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use pz_render_shared::world::{HighlightLook, SquarePos};

	fn highlight(green: f32) -> ObjectHighlight {
		ObjectHighlight {
			pos: SquarePos::new(1, 2, 0),
			index: 1,
			look: HighlightLook {
				tint: Some([0.9, green, 0.0, 1.0]),
				outline: None,
			},
		}
	}

	#[test]
	fn the_revision_changes_with_the_list_only() {
		let mut held = PlayedObjectHighlights::default();
		held.set(vec![highlight(1.0)]);
		let first = held.revision();
		held.set(vec![highlight(1.0)]);
		assert_eq!(held.revision(), first);
		held.set(vec![highlight(0.5)]);
		assert_ne!(held.revision(), first);
		held.set(Vec::new());
		assert!(held.highlights().is_empty());
	}
}
