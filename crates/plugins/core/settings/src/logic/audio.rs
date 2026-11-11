//! The `audio.*` settings: how sound is made, where the FMOD libraries are, and the master volume.
//!
//! These are plain values, not switches: they sit next to the switch tree, not in it. The settings file has an `[audio]`
//! table and the command line takes `audio.mode=nosound` style pairs; the precedence is the switches' own (built-in
//! default, then the file, then the command line). The environment variable `PZR_AUDIO` is read by the audio side and
//! overrides `audio.mode` (docs/design/audio.md, section 6).
//!
//! Sound is on by default: the built-in mode is `auto` (the install's FMOD, else the fallback mixer, else none). Tools, tests and agent runs
//! turn it off with `--no-sound` or `PZR_AUDIO=nosound`, which a launcher check (`xtask check-silence`) enforces. Per-category volumes are not here yet (task A8 says which volume handle each option moves).
//!
//! ```toml
//! [audio]
//! mode = "nosound"        # off, nosound, live, fallback or auto
//! fmod_dir = "/path/natives"   # default: <install>/natives
//! master_volume = 0.8     # 0 (silent) to 1 (full)
//! ```

use serde::Deserialize;

use crate::logic::error::SettingsError;
use crate::logic::layer::{COMMAND_LINE_ORIGIN, DEFAULT_ORIGIN};

/// The modes `audio.mode` accepts, quietest first. The audio crate parses the same words (`pz_audio::AudioMode`).
pub const AUDIO_MODES: [&str; 5] = ["off", "nosound", "fallback", "live", "auto"];

/// The mode when nothing says otherwise: sound on, from the install's FMOD if it can be loaded.
pub const DEFAULT_AUDIO_MODE: &str = "auto";

/// The master volume when nothing says otherwise.
pub const DEFAULT_MASTER_VOLUME: f32 = 1.0;

const MODE_KEY: &str = "audio.mode";
const FMOD_DIR_KEY: &str = "audio.fmod_dir";
const MASTER_VOLUME_KEY: &str = "audio.master_volume";

/// What one source says about audio.
#[derive(Debug, Clone, PartialEq)]
pub struct AudioLayer {
	/// Where this layer came from, for `explain`.
	pub origin: String,
	/// `audio.mode`, if the source sets it.
	pub mode: Option<String>,
	/// `audio.fmod_dir`, if the source sets it.
	pub fmod_dir: Option<String>,
	/// `audio.master_volume`, if the source sets it.
	pub master_volume: Option<f32>,
}

impl AudioLayer {
	/// A layer that says nothing.
	pub fn empty(origin: &str) -> AudioLayer {
		AudioLayer {
			origin: origin.to_owned(),
			mode: None,
			fmod_dir: None,
			master_volume: None,
		}
	}
}

/// The `[audio]` table as the file text has it.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AudioText {
	mode: Option<String>,
	fmod_dir: Option<String>,
	master_volume: Option<f32>,
}

impl AudioText {
	/// The table checked and turned into a layer.
	pub fn into_layer(
		self,
		origin: &str,
	) -> Result<AudioLayer, SettingsError> {
		let mode = self.mode.map(|text| checked_mode(&text, origin)).transpose()?;
		let master_volume =
			self.master_volume.map(|volume| checked_volume(volume, origin)).transpose()?;
		Ok(AudioLayer {
			origin: origin.to_owned(),
			mode,
			fmod_dir: self.fmod_dir,
			master_volume,
		})
	}
}

fn checked_mode(
	text: &str,
	origin: &str,
) -> Result<String, SettingsError> {
	let word = text.trim().to_ascii_lowercase();
	if AUDIO_MODES.contains(&word.as_str()) {
		return Ok(word);
	}
	Err(SettingsError::BadAudioSetting {
		key: MODE_KEY,
		value: text.to_owned(),
		reason: format!("the modes are {}", AUDIO_MODES.join(", ")),
		origin: origin.to_owned(),
	})
}

fn checked_volume(
	volume: f32,
	origin: &str,
) -> Result<f32, SettingsError> {
	if (0.0..=1.0).contains(&volume) {
		return Ok(volume);
	}
	Err(SettingsError::BadAudioSetting {
		key: MASTER_VOLUME_KEY,
		value: volume.to_string(),
		reason: "the volume is a number from 0 (silent) to 1 (full)".to_owned(),
		origin: origin.to_owned(),
	})
}

/// Reads the `audio.*` pairs of the command line; pairs for anything else are left to the switch layer.
pub fn parse_audio_overrides<S: AsRef<str>>(pairs: &[S]) -> Result<AudioLayer, SettingsError> {
	let mut layer = AudioLayer::empty(COMMAND_LINE_ORIGIN);
	for pair in pairs {
		let Some((key, value)) = pair.as_ref().split_once('=') else {
			continue;
		};
		let (key, value) = (key.trim(), value.trim());
		match key {
			MODE_KEY => layer.mode = Some(checked_mode(value, COMMAND_LINE_ORIGIN)?),
			FMOD_DIR_KEY => layer.fmod_dir = Some(value.to_owned()),
			MASTER_VOLUME_KEY => {
				let volume: f32 = value.parse().map_err(|_| SettingsError::BadOverride {
					text: pair.as_ref().to_owned(),
					reason: "the volume is a number from 0 to 1".to_owned(),
				})?;
				layer.master_volume = Some(checked_volume(volume, COMMAND_LINE_ORIGIN)?);
			}
			other if other.starts_with("audio.") => {
				return Err(SettingsError::BadOverride {
					text: pair.as_ref().to_owned(),
					reason: format!(
						"the audio keys are {MODE_KEY}, {FMOD_DIR_KEY} and {MASTER_VOLUME_KEY}"
					),
				});
			}
			_ => {}
		}
	}
	Ok(layer)
}

/// A value and the source that decided it.
#[derive(Debug, Clone, PartialEq)]
pub struct Decided<T> {
	/// The value.
	pub value: T,
	/// Which layer set it.
	pub origin: String,
}

/// The audio settings after the layers are added up.
#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedAudio {
	/// `audio.mode`, one of [`AUDIO_MODES`].
	pub mode: Decided<String>,
	/// `audio.fmod_dir`; none means `<install>/natives`.
	pub fmod_dir: Decided<Option<String>>,
	/// `audio.master_volume`.
	pub master_volume: Decided<f32>,
}

impl ResolvedAudio {
	/// One line saying a key's value and where it came from, for the debug console (`explain audio.mode`).
	pub fn explain(
		&self,
		key: &str,
	) -> Option<String> {
		match key {
			MODE_KEY => Some(format!("{key} = {} ({})", self.mode.value, self.mode.origin)),
			FMOD_DIR_KEY => Some(format!(
				"{key} = {} ({})",
				self.fmod_dir.value.as_deref().unwrap_or("<install>/natives"),
				self.fmod_dir.origin
			)),
			MASTER_VOLUME_KEY => Some(format!(
				"{key} = {} ({})",
				self.master_volume.value, self.master_volume.origin
			)),
			_ => None,
		}
	}
}

/// Adds the layers up, lowest first: a later layer's value replaces an earlier one, key by key.
pub fn resolve_audio(layers: &[AudioLayer]) -> ResolvedAudio {
	let mut resolved = ResolvedAudio {
		mode: Decided {
			value: DEFAULT_AUDIO_MODE.to_owned(),
			origin: DEFAULT_ORIGIN.to_owned(),
		},
		fmod_dir: Decided {
			value: None,
			origin: DEFAULT_ORIGIN.to_owned(),
		},
		master_volume: Decided {
			value: DEFAULT_MASTER_VOLUME,
			origin: DEFAULT_ORIGIN.to_owned(),
		},
	};
	for layer in layers {
		if let Some(mode) = &layer.mode {
			resolved.mode = decided(mode.clone(), layer);
		}
		if let Some(dir) = &layer.fmod_dir {
			resolved.fmod_dir = decided(Some(dir.clone()), layer);
		}
		if let Some(volume) = layer.master_volume {
			resolved.master_volume = decided(volume, layer);
		}
	}
	resolved
}

fn decided<T>(
	value: T,
	layer: &AudioLayer,
) -> Decided<T> {
	Decided {
		value,
		origin: layer.origin.clone(),
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::logic::file::parse_settings_file;

	#[test]
	fn with_nothing_written_down_the_mode_is_auto_and_the_volume_full() {
		let resolved = resolve_audio(&[]);
		assert_eq!(resolved.mode.value, "auto");
		assert_eq!(resolved.master_volume.value, 1.0);
		assert_eq!(resolved.fmod_dir.value, None);
		assert_eq!(resolved.mode.origin, DEFAULT_ORIGIN);
	}

	#[test]
	fn the_file_is_read_and_the_command_line_wins_key_by_key() {
		let file = parse_settings_file(
			"[audio]\nmode = \"Live\"\nfmod_dir = \"/natives\"\nmaster_volume = 0.5\n",
		)
		.unwrap();
		let line = parse_audio_overrides(&["audio.mode=nosound", "quirk-x=true"]).unwrap();
		let resolved = resolve_audio(&[file.audio, line]);
		assert_eq!(resolved.mode.value, "nosound");
		assert_eq!(resolved.mode.origin, COMMAND_LINE_ORIGIN);
		assert_eq!(resolved.fmod_dir.value.as_deref(), Some("/natives"));
		assert_eq!(resolved.master_volume.value, 0.5);
		assert_eq!(
			resolved.explain("audio.master_volume").unwrap(),
			"audio.master_volume = 0.5 (settings file)"
		);
	}

	#[test]
	fn a_mode_that_is_not_one_of_the_five_and_a_volume_outside_zero_to_one_are_refused() {
		for bad in [
			"[audio]\nmode = \"loud\"",
			"[audio]\nmaster_volume = 1.5",
			"[audio]\nmaster_volume = -0.1",
			"[audio]\nvolume = 1",
		] {
			assert!(parse_settings_file(bad).is_err(), "{bad:?}");
		}
		for bad in [
			"audio.mode=loud",
			"audio.master_volume=loud",
			"audio.master_volume=2",
			"audio.volume=1",
		] {
			assert!(parse_audio_overrides(&[bad]).is_err(), "{bad:?}");
		}
	}

	#[test]
	fn the_switch_layer_leaves_audio_pairs_alone() {
		let layer = crate::logic::layer::parse_command_line_overrides(&[
			"audio.mode=nosound",
			"quirk-x=true",
		])
		.unwrap();
		assert_eq!(layer.switches.len(), 1);
	}
}
