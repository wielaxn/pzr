//! Light: what colour each square of the world is lit with, and how a picture is multiplied by it.
//!
//! Pure rules, no scheduler and no world: the world is read through [`LightSurroundings`]. The renderer plugin feeds it the squares and
//! draws with the answer.
//!
//! - [`sky_light`]: the climate numbers to the colour of the sky on an open square (`spec/render/lighting-sky.md` LS1 to LS3, LS6).
//! - [`ClimateLight::at_hour`]: the numbers a clear day holds at an hour, for a run that fixes the hour (LS11, LS12).
//! - [`LightGrid`]: the ground light of every square of an area, the flow of daylight into buildings, the fractions at the edge of what
//!   the player has seen, the largest-channel rule for sources, and the four floor vertex colours of every square (`lighting-grid.md`
//!   LG2, LG3, LG7; `vision-darkening.md` VD2 to VD4; `lighting.md` Li9, Li19).
//! - [`interpolate_floor_light`], [`wall_corner_lights`]: the colours of a dropped item, a floor and a wall quad (`lighting-draw.md`
//!   LD1, LD2, LD5).

pub mod logic;

pub use logic::*;
