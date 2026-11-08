//! What the frame loop plays beside the window: a game that is told the keys held and the time that passed, once a frame, and says where
//! the camera should look.

use std::time::Duration;

use pz_camera::logic::camera::HeldDirections;
use pz_render_shared::projection::FollowedPosition;

/// What a frame gives the game: the keys held and the real time since the last frame.
#[derive(Debug, Clone, Copy)]
pub struct PlayInput {
	pub held: HeldDirections,
	pub elapsed: Duration,
}

/// A game running beside the window.
pub trait Play {
	/// Runs what is owed for this frame. The place the camera follows, once there is one.
	fn step(
		&mut self,
		input: PlayInput,
	) -> Option<FollowedPosition>;

	/// What happened so far, for the report.
	fn summary(&self) -> serde_json::Value;

	/// Leaves the game in order: a session says goodbye, a world is saved.
	fn finish(&mut self) {}
}
