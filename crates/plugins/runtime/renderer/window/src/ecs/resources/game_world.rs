//! The world of the game the window shows, when it shows one.

use pz_render_shared::world::SharedTerrain;

/// The one world of the game on screen, which the simulation changes and the scene thread draws: its revision tells the window a picture it
/// holds is out of date even when the camera has not moved. Empty for a window that plays no game.
#[derive(Default)]
pub struct GameWorld(pub Option<SharedTerrain>);

impl GameWorld {
	/// How many edits the world has had (0 without a game).
	pub fn revision(&self) -> u64 {
		self.0.as_ref().map_or(0, |world| world.read().revision().0)
	}
}
