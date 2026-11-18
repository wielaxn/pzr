//! The light of a picture: the sky light from the climate, what the player has seen, and the colour each square and each sprite is drawn with
//! (`spec/render/lighting-sky.md`, `lighting-grid.md`, `lighting-draw.md`, `vision-darkening.md`). The rules themselves are in `pz-light`; the
//! renderer's part is to read the world and the player's sight into them and to turn their answers into sprite colours.
//!
//! - [`sky`]: the sky light of a shot. [`LiveClimate`]: the climate of a game being played, which a client's pictures take it from.
//! - [`SeenSquares`] and [`just_ahead`]: the squares the player has seen (VD1, LG9).
//! - [`LevelFacts`]: what the light rules read of one level, as arrays kept per chunk.
//! - [`SquareLights`]: the light grids of a picture, one per level it draws. [`KeptLights`] and [`LightRate`] renew them at the stock's `lightFPS`.
//! - [`SpriteLight`] and [`lit_as`]: the colours a sprite is multiplied by (LD1 to LD4).

pub mod just_ahead;
mod lamp_sources;
mod level_facts;
mod light_cache;
mod live_climate;
mod object_outline;
mod object_tint;
mod seen_squares;
pub mod sky;
mod sprite_light;
mod square_lights;
pub use ported::vision_shadow;
mod ported;

pub use lamp_sources::{LampRules, ROOM_LIGHT, SwitchStates, lamp_light, room_starts_lit};
pub use level_facts::LevelFacts;
pub use live_climate::LiveClimate;
pub use object_outline::{
	OUTLINE_MIX, OUTLINE_OFFSET, OUTLINE_REACH, ObjectOutline, drawn_outline_colour, outline_profile,
	silhouette_mark,
};
pub use object_tint::{ObjectTint, TINT_MIX, TINT_OFFSET, TINT_SHIFT, tinted_pixel};
pub use light_cache::{
	DEFAULT_LIGHT_FPS, KeptLights, LightInputs, LightRate, MarkedFor, is_due_for_marking,
	with_pan_margin,
};
pub use pz_light::{CornerPieceLight, FLOW_REACH_SQUARES, Light, WallLight};
pub use seen_squares::SeenSquares;
pub use sprite_light::{LightRole, LightShape, LitAs, SpriteLight, lit_as, lit_as_named};
pub use square_lights::{SquareLights, SwitchRules};
