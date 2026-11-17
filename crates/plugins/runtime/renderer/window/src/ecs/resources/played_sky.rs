//! The sky and the weather of the game on screen, as the game last said.

use pz_render_shared::lighting::LiveClimate;
use pz_render_shared::weather::LiveWeather;

/// What the game's climate manager and clock tell the pictures. Empty for a window that plays no game, or a game that has no climate (its pictures are
/// lit as a clear noon and show no weather).
#[derive(Debug, Default)]
pub struct PlayedSky {
	/// The light of the day and the ground's snow: what changes by the game minute and draws the canvas again.
	pub climate: Option<LiveClimate>,
	/// The channels of this frame that the layers over the canvas follow (rain, fog, cloud, wind).
	pub weather: Option<LiveWeather>,
}
