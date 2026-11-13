//! What the player's light remembers from picture to picture: the squares he has seen, the last grids made from them, and how often they are renewed
//! (`spec/render/vision-darkening.md` VD1, `lighting-grid.md` LG10).

use std::time::Instant;

use crate::lighting::vision_shadow::DEFAULT_VIEW_CONE_OPACITY;
use crate::lighting::{KeptLights, LightRate, MarkedFor, SeenSquares};

/// The squares the local player has seen, the light grids of the last picture and the rate they are renewed at. A picture of a world nobody has
/// looked at starts the memory empty ([`SeenBefore::Nothing`](crate::types::picture_request::SeenBefore)) and keeps no grids.
#[derive(Debug)]
pub struct PlayerLight {
	pub seen: SeenSquares,
	pub kept: Option<KeptLights>,
	/// Where the player stood, and when, the last time the squares he can see were added to the memory.
	pub marked: Option<(MarkedFor, Instant)>,
	/// The last request did not mark what the player can see because one renewal had not yet passed since the last marking: a picture of the
	/// same camera asked for after it will, and the squares seen in between then show (`lighting-grid.md` LG10).
	pub marking_waits: bool,
	/// The stock's `lightFPS`.
	pub rate: LightRate,
	/// The host gave a rate (`set_light_fps`): the marking waits for a renewal between two places of the player. Without it every picture is marked.
	pub rate_is_given: bool,
	/// The stock's `viewConeOpacity`: the steps of black in the vision polygon's shadow.
	pub view_cone_opacity: f32,
}

impl Default for PlayerLight {
	fn default() -> PlayerLight {
		PlayerLight {
			seen: SeenSquares::default(),
			kept: None,
			marked: None,
			marking_waits: false,
			rate: LightRate::default(),
			rate_is_given: false,
			view_cone_opacity: DEFAULT_VIEW_CONE_OPACITY,
		}
	}
}
