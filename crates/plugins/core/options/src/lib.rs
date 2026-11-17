//! The stock game's own options, as resources (design: `docs/design/engine-settings.md`, "Two layers").
//!
//! The base game has three option files, and the shipped Lua reads and writes them through the Lua-visible API: the client options
//! (`options.ini` in the cache folder), the server options (`<server>.ini`) and the sandbox variables. This crate is where the engine
//! holds them. Nothing here is an engine setting of ours: a setting the stock has lives here and nowhere else (the test in
//! `pz-engine-settings` fails when a name is in both places).
//!
//! - [`logic`]: reading and writing the files (the readers are `pz-data-options`), the `option.NAME=VALUE` overrides, the names
//!   the stock owns, the listing for `pzr settings list`.
//! - [`types`]: the files a run reads, the error.
//! - [`ecs`]: [`OptionsPlugin`], the stores ([`ClientOptionsStore`], [`ServerSettings`], [`SandboxVariables`]), the typed groups
//!   of the client options ([`ControlOptions`], [`SoundOptions`], [`GraphicsOptions`], [`ZoomOptions`], [`AimMarkerOptions`], [`LightingOptions`]) and the setter API
//!   ([`set_client_option`], [`save_client_options`]) the Lua class will call.

pub mod ecs;
pub mod logic;
pub mod types;

pub use ecs::option_setter::{save_client_options, set_client_option};
pub use ecs::plugin::OptionsPlugin;
pub use ecs::resources::aim_marker_options::AimMarkerOptions;
pub use ecs::resources::client_options_store::ClientOptionsStore;
pub use ecs::resources::control_options::ControlOptions;
pub use ecs::resources::debug_options::DebugOptions;
pub use ecs::resources::graphics_options::GraphicsOptions;
pub use ecs::resources::lighting_options::LightingOptions;
pub use ecs::resources::sandbox_variables::SandboxVariables;
pub use ecs::resources::server_settings::ServerSettings;
pub use ecs::resources::sound_options::SoundOptions;
pub use ecs::resources::stock_key_bindings::StockKeyBindings;
pub use ecs::resources::zoom_options::ZoomOptions;
pub use logic::debug_option_table::STOCK_OPTION_COUNT;
pub use logic::key_file::{KEY_FILE_VERSION, ParsedKeyFile, parse_key_file};
pub use logic::load::{LoadedOptions, load_options};
pub use logic::overrides::{OptionOverrides, STOCK_OPTION_PREFIX, parse_option_overrides};
pub use logic::stock_binding_names::STOCK_BINDING_NAMES;
pub use logic::stock_names::{StockFile, StockName, stock_key_binding_names, stock_option_names};
pub use types::debug_option::DebugOption;
pub use types::option_error::OptionsError;
pub use types::option_files::{DEFAULT_SERVER_NAME, OptionFiles};
pub use types::stock_key_binding::StockKeyBinding;
