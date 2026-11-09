//! How the played character's body stands, as the game last said, and how many times that changed.

use pz_render_shared::ecs::resources::played_body::PlayedBody;

/// The body the scene thread draws the played character with, and a count of its changes: the number goes into the view description, so a picture
/// of the same camera is asked for again when the pose or the facing moved.
#[derive(Debug, Default)]
pub struct PlayedBodyState {
	pub body: PlayedBody,
	pub serial: u64,
}

impl PlayedBodyState {
	/// Takes the body the game gave; counts a change.
	pub fn set(
		&mut self,
		body: PlayedBody,
	) {
		if self.body != body {
			self.body = body;
			self.serial += 1;
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_serial_counts_changes_of_the_body_and_not_repeats() {
		let mut state = PlayedBodyState::default();
		assert_eq!(state.serial, 0);
		let turned = PlayedBody {
			angle: Some(1.0),
			..PlayedBody::default()
		};
		state.set(turned.clone());
		state.set(turned.clone());
		assert_eq!(state.serial, 1, "the same body twice is one change");
		state.set(PlayedBody::default());
		assert_eq!(state.serial, 2);
	}
}
