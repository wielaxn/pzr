//! Time of day and the calendar: the in-game clock (spec calendar-climate K1 to K5, body-skills B0) and the world age derived from it.
//!
//! - [`logic`]: the pure rules: [`WorldClock`], the world-age arithmetic, the start options.
//! - [`ecs`]: [`ClimatePlugin`], the [`WorldClock`] resource and the two systems of the Clock stage, `advance_clock` and
//!   `derive_world_age`.
//!
//! Seasons, weather and temperature are not specified yet.

pub mod ecs;
pub mod logic;

pub use ecs::plugin::ClimatePlugin;
pub use logic::age::{clock_reading_at_age, world_age_in_hours};
pub use logic::clock::{ClockStart, DEFAULT_DAY_LENGTH_MINUTES, WorldClock};
pub use logic::error::ClockError;
pub use logic::start_options::StartOptions;
