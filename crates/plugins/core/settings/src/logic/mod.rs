//! The pure rules of the engine settings: the registry of switches, profiles as namespace trees, the settings file, and the
//! split between server-wide and client-local values. Kept in the module paths of `pz-settings`
//!. Design: `docs/design/engine-settings.md`; the switch list is `docs/parity/fixes.md`.
//!
//! This code knows no domain crate. The crate that owns a switch declares it as a constant [`SwitchDecl`] and the program passes
//! all declarations to [`Registry::new`] at start-up. [`load`] then reads the settings file text and the command-line pairs and
//! returns a [`ResolvedSettings`] with a boolean and a reason for every switch.
//!
//! - [`audio`]: the `audio.*` values (mode, FMOD folder, master volume) and their precedence chain.
//! - [`numbers`]: quantities that are not yes or no (`[numbers]` and `number.*` pairs), declared as [`NumberDecl`].
//! - [`keys`]: key bindings (`[keys]` and `key.*` pairs), declared as [`KeyDecl`].
//! - [`catalog`]: the text `pzr settings list` prints: every switch with its kind and default per profile, every number, every key.
//! - [`switch`]: the declaration of one switch and its kind and scope.
//! - [`registry`]: all declarations, checked.
//! - [`namespace`]: the dotted namespace tree.
//! - [`profile`]: profiles as includes and excludes of namespaces, and the three built-in ones.
//! - [`layer`], [`file`]: the sources of the precedence chain (default, settings file, command line).
//! - [`resolve`]: layers to values, with reasons. `render` prints `explain` and `list`.
//! - [`server`]: the values a server sends to joining clients, and the client-side resolution.

pub mod audio;
pub mod catalog;
pub mod error;
pub mod file;
pub mod key_decl;
pub mod keys;
pub mod layer;
pub mod namespace;
pub mod number_decl;
pub mod numbers;
pub mod profile;
pub mod registry;
mod render;
pub mod resolve;
pub mod server;
pub mod stock_key_decl;
pub mod switch;

pub use self::audio::{
	AUDIO_MODES, AudioLayer, ResolvedAudio, parse_audio_overrides, resolve_audio,
};
pub use self::catalog::catalog_text;
pub use self::error::SettingsError;
pub use self::file::{SettingsFile, parse_settings_file};
pub use self::key_decl::KeyDecl;
pub use self::keys::{KeyNames, load_keys, parse_key_overrides};
pub use self::layer::{
	COMMAND_LINE_ORIGIN, DEFAULT_ORIGIN, FILE_ORIGIN, Layer, default_layer,
	parse_command_line_overrides,
};
pub use self::number_decl::NumberDecl;
pub use self::numbers::{load_declared_numbers, load_numbers, parse_number_overrides};
pub use self::profile::{
	CLEAN_PROFILE, DEFAULT_PROFILE, FAITHFUL_COSMETIC_PROFILE, FAITHFUL_PROFILE, Profile, Rule,
	built_in_profiles,
};
pub use self::registry::Registry;
pub use self::resolve::{Reason, ResolvedSettings, ResolvedSwitch, resolve};
pub use self::server::{ServerSwitchValues, resolve_as_client};
pub use self::stock_key_decl::StockKeyDecl;
pub use self::switch::{SwitchDecl, SwitchKind, SwitchScope};

/// The whole precedence chain: built-in default, then the settings file text (if any), then command-line
/// `key=value` pairs. Resolves for a server or a single-player run; for a joined client use
/// [`load_layers`] and [`resolve_as_client`].
pub fn load<S: AsRef<str>>(
	registry: &Registry,
	file_text: Option<&str>,
	command_line: &[S],
) -> Result<ResolvedSettings, SettingsError> {
	let (profiles, layers) = load_layers(file_text, command_line)?;
	resolve(registry, &profiles, &layers)
}

/// The chain as data: the profiles the file defines, and the layers lowest first.
pub fn load_layers<S: AsRef<str>>(
	file_text: Option<&str>,
	command_line: &[S],
) -> Result<(Vec<Profile>, Vec<Layer>), SettingsError> {
	let mut layers = vec![default_layer()];
	let mut profiles = Vec::new();
	if let Some(text) = file_text {
		let file = parse_settings_file(text)?;
		layers.push(file.layer);
		profiles = file.profiles;
	}
	layers.push(parse_command_line_overrides(command_line)?);
	Ok((profiles, layers))
}

/// The audio values: built-in default, then the `[audio]` table of the settings file text (if any), then the `audio.*`
/// command-line pairs. Everything else in the file and the pairs is the switches' business ([`load`]).
pub fn load_audio<S: AsRef<str>>(
	file_text: Option<&str>,
	command_line: &[S],
) -> Result<ResolvedAudio, SettingsError> {
	let mut layers = Vec::new();
	if let Some(text) = file_text {
		layers.push(parse_settings_file(text)?.audio);
	}
	layers.push(parse_audio_overrides(command_line)?);
	Ok(resolve_audio(&layers))
}
