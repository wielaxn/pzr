//! The settings of a run against the registry of the whole engine.

use std::path::Path;

use pz_settings::Settings;

use crate::logic::registry::engine_registry;

/// Resolves every setting of a run from the text of a settings file (if any) and the command-line pairs. A switch, number or key action
/// that no plugin declares is an error that lists the names that exist.
pub fn resolve_engine_settings<S: AsRef<str>>(
	file_text: Option<&str>,
	command_line: &[S],
) -> Result<Settings, String> {
	Settings::resolve(&engine_registry(), file_text, command_line).map_err(|why| why.to_string())
}

/// Like [`resolve_engine_settings`], reading the settings file at `path` (no path reads no file; a file that cannot be read is an error).
pub fn resolve_engine_settings_from_file<S: AsRef<str>>(
	path: Option<&Path>,
	command_line: &[S],
) -> Result<Settings, String> {
	let text = match path {
		Some(path) => Some(
			std::fs::read_to_string(path)
				.map_err(|why| format!("cannot read {}: {why}", path.display()))?,
		),
		None => None,
	};
	resolve_engine_settings(text.as_deref(), command_line)
}
