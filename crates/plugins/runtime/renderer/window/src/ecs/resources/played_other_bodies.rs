//! The bodies of the game's world besides the played character's, as the game last said.

use pz_render_shared::types::other_body::OtherBody;

/// The zombies and other people the pictures of the game draw over the world.
#[derive(Debug, Default)]
pub struct PlayedOtherBodies {
	pub bodies: Vec<OtherBody>,
}
