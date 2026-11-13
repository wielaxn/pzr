//! The one registry of the engine's settings (design: `docs/design/engine-settings.md`).
//!
//! Every plugin that has a switch, a number or a key action declares it as constant data in its own crate. This crate joins those
//! declarations in one place, so a program that reads the settings (the client, the single-player simulation, the offscreen renderer)
//! accepts exactly the same names: `--set SLUG=true|false`, `--set number.NAME=value`, `--set key.ACTION=KEY`, the settings file and
//! `--profile`. A new owner adds its declarations to [`logic::owners`] and to nothing else.
//!
//! These are the engine's own settings and only those. The stock game's options (`options.ini`, the server ini, the sandbox variables)
//! are `pz-options`; a name the stock has is never declared here. `pzr settings list`
//! prints both layers, each in its own section.

pub mod logic;

pub use logic::catalog::list_settings_text;
pub use logic::registry::engine_registry;
pub use logic::resolve::{resolve_engine_settings, resolve_engine_settings_from_file};
pub use pz_settings::Settings;
