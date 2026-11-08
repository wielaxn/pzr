//! Engine settings: the registry of switches, profiles as namespace trees, the settings file, and the split between server-wide and
//! client-local values (design: `docs/design/engine-settings.md`).
//!
//! - [`logic`]: the pure rules; the paths `pz_settings::Registry`,
//!   `pz_settings::load` and so on are re-exported here as they were.
//! - [`ecs`]: [`SettingsPlugin`] and the [`Settings`] resource it inserts.

pub mod ecs;
pub mod logic;

pub use ecs::plugin::SettingsPlugin;
pub use ecs::resources::settings::Settings;
pub use logic::*;
