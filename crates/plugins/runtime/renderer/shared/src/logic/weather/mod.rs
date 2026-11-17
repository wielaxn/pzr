//! The weather layers of a picture: the particle layers of precipitation and cloud (`spec/render/weather-draw.md` WD1 to WD7a). The layers
//! follow the climate's channels by fixed steps per update ([`SteppedValues`]), keep the positions of their particles between pictures
//! ([`WeatherLayer`]) and hand a picture its rectangles ([`WeatherDraw`]); the GPU view draws them.

mod channels;
mod clouds;
mod draw;
mod fog;
mod frame;
mod from_shot;
mod layer;
mod live;
mod mask;
mod options;
mod rain;
mod random;
mod slant;
mod snow;
mod snow_ground;
mod steps;
mod textures;
mod tiling;

pub use channels::{WeatherChannels, WeatherView};
pub use draw::{ParticleQuad, WeatherDraw, WeatherSprite};
pub use fog::{FOG_LEVELS, FogLook, FogRect, fog_rects};
pub use frame::{LayerRun, PartOfCanvas, WeatherFrame, WorldFacts, update_multiplier};
pub use from_shot::{channels_of_shot, drawn_fog_of, facts_frame, weather_frame_of_shot};
pub use layer::{WeatherLayer, shown_share_of_zoom, zoom_enlargement};
pub use live::LiveWeather;
pub use mask::{WeatherMask, building_mask};
pub use options::{FogQuality, PrecipitationDrawing, WeatherOptions};
pub use random::WeatherRandom;
pub use slant::{layer_angle_degrees, particle_angle_degrees};
pub use snow_ground::{Side, edge_tiles, full_tile, is_full_snow, tile_name, variant_at};
pub use steps::{SteppedValues, drawn_precipitation, step_toward};
pub use textures::{AtlasRect, WeatherTextures};
