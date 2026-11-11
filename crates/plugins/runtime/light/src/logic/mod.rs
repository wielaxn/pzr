//! The light rules, one file to a rule.

pub mod climate_light;
pub mod edge_fraction;
pub mod flow;
pub mod grid;
pub mod interpolate;
pub mod light;
pub mod natural_day;
pub mod sky_light;
pub mod source;
pub mod source_field;
pub mod surroundings;
pub mod vertex_light;
pub mod wall_light;

pub use climate_light::{ClimateLight, ExteriorColour, NightDarkness, SkySettings};
pub use grid::{FLOW_REACH_SQUARES, LightArea, LightGrid};
pub use interpolate::interpolate_floor_light;
pub use light::Light;
pub use sky_light::{ambient_light, sky_light};
pub use source::{LONGEST_RADIUS, LightSource};
pub use source_field::{light_of_room, light_of_sources, line_is_clear};
pub use surroundings::{EdgeLight, LightSurroundings};
pub use wall_light::{WallSides, wall_corner_lights};
