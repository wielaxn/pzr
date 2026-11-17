//! Time of day, the calendar and the climate: the in-game clock (spec calendar-climate K1 to K5, body-skills B0), the world age derived from it
//! and the climate manager (calendar-climate C1 to C5, live-start LS18).
//!
//! - [`logic`]: the pure rules: [`WorldClock`], the world-age arithmetic, the start options, the natural climate and the season's values.
//! - [`types`]: the channels, colours and settings the manager is made of.
//! - [`ecs`]: [`ClimatePlugin`], the [`WorldClock`] and [`ClimateManager`] resources and the systems: `advance_clock` and `derive_world_age` in
//!   the Clock stage, `update_climate` in the Climate stage.
//!
//! Weather periods (rain, snow, fog spells) are not generated yet.

pub mod ecs;
pub mod forecast;
pub mod global_light;
pub mod fog;
pub mod logic;
pub mod puddles;
pub mod snow;
pub mod thunder;
pub mod types;
pub mod weather_period;

pub use ecs::plugin::ClimatePlugin;
pub use ecs::resources::climate_manager::ClimateManager;
pub use logic::age::{clock_reading_at_age, world_age_in_hours};
pub use logic::clock::{ClockStart, DEFAULT_DAY_LENGTH_MINUTES, WorldClock};
pub use logic::error::ClockError;
pub use logic::start_options::StartOptions;
