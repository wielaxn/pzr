//! The settings plugin: reads the settings file and the command line once, when the app is built, and keeps the result as a resource.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use pz_entities::{Plugin, PluginCtx};

use crate::ecs::resources::settings::Settings;
use crate::logic::{Registry, SettingsError};

/// Gives an app the [`Settings`] resource.
///
/// The load is the start-up step: the tick has no start-up stage, so the file is read and resolved when the plugin value is made
/// (where a mistake in the file can still be reported to the caller) and `build` only puts the result into the app.
pub struct SettingsPlugin {
	settings: Settings,
}

impl SettingsPlugin {
	/// The settings of a program with no switches of its own: the file at `path` (a missing file says nothing, as no path) and the
	/// command-line pairs, against a registry with no declarations.
	pub fn resolve<S: AsRef<str>>(
		path: Option<&Path>,
		command_line: &[S],
	) -> Result<SettingsPlugin, SettingsError> {
		SettingsPlugin::resolve_with(&Registry::new(&[])?, path, command_line)
	}

	/// Like [`SettingsPlugin::resolve`] against the registry the host assembled: the switches, numbers and key actions every owner declared.
	pub fn resolve_with<S: AsRef<str>>(
		registry: &Registry,
		path: Option<&Path>,
		command_line: &[S],
	) -> Result<SettingsPlugin, SettingsError> {
		match path {
			Some(path) => SettingsPlugin::from_file(registry, path, command_line),
			None => SettingsPlugin::from_text(registry, None, command_line),
		}
	}

	/// Resolves the settings from the text of a settings file (if any) and command-line `key=value` pairs.
	pub fn from_text<S: AsRef<str>>(
		registry: &Registry,
		file_text: Option<&str>,
		command_line: &[S],
	) -> Result<SettingsPlugin, SettingsError> {
		let settings = Settings::resolve(registry, file_text, command_line)?;
		Ok(SettingsPlugin {
			settings,
		})
	}

	/// Reads the settings file at `path`; a file that does not exist says nothing, as no file at all.
	pub fn from_file<S: AsRef<str>>(
		registry: &Registry,
		path: &Path,
		command_line: &[S],
	) -> Result<SettingsPlugin, SettingsError> {
		let text = match fs::read_to_string(path) {
			Ok(text) => Some(text),
			Err(error) if error.kind() == ErrorKind::NotFound => None,
			Err(error) => {
				return Err(SettingsError::BadSettingsFile(format!("{}: {error}", path.display())));
			}
		};
		SettingsPlugin::from_text(registry, text.as_deref(), command_line)
	}
}

impl Plugin for SettingsPlugin {
	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		ctx.resources.insert(self.settings.clone());
	}
}
