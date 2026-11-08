//! The resolved settings of a run, read by every plugin that has a switch or an audio value.

use crate::logic::{ResolvedAudio, ResolvedSettings};

/// What the settings file and the command line resolved to: a value and a reason for every switch, and the audio values. Made once
/// when the plugin is built; nothing writes it during a run.
#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
	/// Every switch with its value and the layer that decided it.
	pub switches: ResolvedSettings,
	/// The `audio.*` values.
	pub audio: ResolvedAudio,
}

impl Settings {
	/// The value of the switch with this slug, `None` when no such switch is registered.
	pub fn switch(
		&self,
		slug: &str,
	) -> Option<bool> {
		self.switches.value(slug)
	}
}
