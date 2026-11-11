//! What the player's light remembers from picture to picture: the squares he has seen, the last grids made from them, and how often they are renewed
//! (`spec/render/vision-darkening.md` VD1, `lighting-grid.md` LG10).

use std::time::Instant;

use crate::lighting::{KeptLights, LightRate, MarkedFor, SeenSquares};

/// The squares the local player has seen, the light grids of the last picture and the rate they are renewed at. A picture of a world nobody has
/// looked at starts the memory empty ([`SeenBefore::Nothing`](crate::types::picture_request::SeenBefore)) and keeps no grids.
#[derive(Debug, Default)]
pub struct PlayerLight {
	pub seen: SeenSquares,
	pub kept: Option<KeptLights>,
	/// Where the player stood, and when, the last time the squares he can see were added to the memory.
	pub marked: Option<(MarkedFor, Instant)>,
	/// The stock's `lightFPS`.
	pub rate: LightRate,
}
