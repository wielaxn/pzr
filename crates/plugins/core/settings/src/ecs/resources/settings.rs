//! The resolved settings of a run, read by every plugin that has a switch or an audio value.

use std::collections::BTreeMap;

use crate::logic::{
	KeyNames, Registry, ResolvedAudio, ResolvedSettings, SettingsError, load, load_audio,
	load_declared_numbers, load_keys,
};

/// What the settings file and the command line resolved to: a value and a reason for every switch, and the audio values. Made once
/// when the plugin is built; nothing writes it during a run.
#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
	/// Every switch with its value and the layer that decided it.
	pub switches: ResolvedSettings,
	/// The `audio.*` values.
	pub audio: ResolvedAudio,
	/// Every declared number with its value (the starting value when none was given).
	pub numbers: BTreeMap<String, f64>,
	/// The key names the settings rebind, by action; an action not in the map keeps its declared keys.
	pub keys: KeyNames,
}

impl Settings {
	/// Resolves every setting of a run from the text of a settings file (if any) and the command-line `key=value` pairs, against the
	/// registry the host assembled. A switch, number or key action nobody declared is an error that lists the declared ones.
	pub fn resolve<S: AsRef<str>>(
		registry: &Registry,
		file_text: Option<&str>,
		command_line: &[S],
	) -> Result<Settings, SettingsError> {
		Ok(Settings {
			switches: load(registry, file_text, command_line)?,
			audio: load_audio(file_text, command_line)?,
			numbers: load_declared_numbers(registry, file_text, command_line)?,
			keys: load_keys(registry, file_text, command_line)?,
		})
	}

	/// The value of the switch with this slug, `None` when no such switch is registered.
	pub fn switch(
		&self,
		slug: &str,
	) -> Option<bool> {
		self.switches.value(slug)
	}
}
