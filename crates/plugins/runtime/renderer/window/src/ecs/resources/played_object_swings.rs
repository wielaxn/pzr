//! The doors and gates of the game on screen that are swinging, as the game last said.

use std::sync::Arc;

use pz_render_shared::world::ObjectSwing;

/// The swings the pictures of the game draw, and a number that changes when they do (the scene asks for a new picture then).
#[derive(Debug, Default)]
pub struct PlayedObjectSwings {
	swings: Arc<Vec<ObjectSwing>>,
	revision: u64,
}

impl PlayedObjectSwings {
	/// Takes the game's list; a list equal to the one held changes nothing.
	pub fn set(
		&mut self,
		swings: Vec<ObjectSwing>,
	) {
		if *self.swings != swings {
			self.swings = Arc::new(swings);
			self.revision += 1;
		}
	}

	/// The swings, shared with the scene thread.
	pub fn swings(&self) -> Arc<Vec<ObjectSwing>> {
		self.swings.clone()
	}

	/// Changes each time the list does.
	pub fn revision(&self) -> u64 {
		self.revision
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use pz_render_shared::world::SquarePos;

	fn swing(seconds: f32) -> ObjectSwing {
		let mut swing = ObjectSwing::new(SquarePos::new(1, 2, 0), 0, true, 0.5);
		swing.seconds = seconds;
		swing
	}

	#[test]
	fn the_revision_changes_with_the_list_only() {
		let mut held = PlayedObjectSwings::default();
		held.set(vec![swing(0.1)]);
		let first = held.revision();
		held.set(vec![swing(0.1)]);
		assert_eq!(held.revision(), first);
		held.set(vec![swing(0.14)]);
		assert_ne!(held.revision(), first);
	}
}
