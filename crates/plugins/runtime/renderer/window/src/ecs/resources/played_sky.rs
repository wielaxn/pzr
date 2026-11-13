//! The sky of the game on screen, as the game last said.

use pz_render_shared::lighting::LiveClimate;

/// The climate the pictures of the game are lit by: what the game's climate manager and clock read. Empty for a window that plays no game, or a
/// game that has no climate (its pictures are lit as a clear noon).
#[derive(Debug, Default)]
pub struct PlayedSky(pub Option<LiveClimate>);
