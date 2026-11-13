//! Which backend runs: the setting `audio.mode`, the environment variable `PZR_AUDIO` that overrides it, and the one function
//! that opens a backend from them (docs/design/audio.md, section 6).
//!
//! Silence is the default. The library default is `off`; every tool, launcher and agent entry point exports
//! `PZR_AUDIO=nosound` (or `off`), and the variable wins over the settings file, so a tool cannot reach a sound device by
//! accident.

use std::path::PathBuf;

use crate::backend::fmod::{FmodBackend, FmodSettings};
use crate::backend::silent::Silent;
use crate::logic::sound_backend::{FmodOutput, SoundBackend};

/// The environment variable that overrides the `audio.mode` setting.
pub const AUDIO_MODE_ENVIRONMENT_VARIABLE: &str = "PZR_AUDIO";

/// The environment variable that names the file the FMOD call trace is written to (`pzr-audio-trace/1`). Never set by default.
// pzr:ext D232 a file named here gets a trace of every FMOD call; the stock writes none
pub const TRACE_FILE_ENVIRONMENT_VARIABLE: &str = "PZR_AUDIO_TRACE_FILE";

/// How sound is made.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AudioMode {
	/// No sound and no library: the [`Silent`] backend. The default.
	#[default]
	Off,
	/// The real FMOD with a silent output that opens no device and runs as fast as it is updated.
	NoSound,
	/// The real FMOD with a silent output that opens no device and keeps real-time pace: an instance lasts as long as its sample. For the
	/// call-trace harness (`PZR_AUDIO=nosound-realtime`).
	// pzr:ext D231 a no-sound mode at real-time pace for the call-trace harness; the stock has no no-sound mode of its own
	NoSoundRealTime,
	/// The real FMOD with the platform's sound device.
	Live,
	/// The small software mixer for loose files, for when FMOD is unusable. Not built yet (task A10): runs as `Off`.
	Fallback,
	/// `Live` if FMOD loads, else `Fallback`, else `Off`.
	Auto,
}

impl AudioMode {
	/// The mode a setting or variable text names (any letter case, spaces around ignored); none for anything else.
	pub fn parse(text: &str) -> Option<AudioMode> {
		match text.trim().to_ascii_lowercase().as_str() {
			"off" => Some(AudioMode::Off),
			"nosound" => Some(AudioMode::NoSound),
			"nosound-realtime" => Some(AudioMode::NoSoundRealTime),
			"live" => Some(AudioMode::Live),
			"fallback" => Some(AudioMode::Fallback),
			"auto" => Some(AudioMode::Auto),
			_ => None,
		}
	}

	/// The text that names the mode in settings.
	pub fn name(self) -> &'static str {
		match self {
			AudioMode::Off => "off",
			AudioMode::NoSound => "nosound",
			AudioMode::NoSoundRealTime => "nosound-realtime",
			AudioMode::Live => "live",
			AudioMode::Fallback => "fallback",
			AudioMode::Auto => "auto",
		}
	}
}

/// The mode chosen from the setting and the variable, and anything worth telling the owner about how.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModeChoice {
	/// The mode.
	pub mode: AudioMode,
	/// Why the choice is not simply what was asked, when it is not.
	pub note: Option<String>,
}

/// Picks the mode: the variable wins over the setting, and no value at all is [`AudioMode::Off`]. A text that names no mode
/// is also `Off` (the quiet choice), with a note.
pub fn resolve_mode(
	setting: Option<&str>,
	variable: Option<&str>,
) -> ModeChoice {
	let (text, source) = match (variable, setting) {
		(Some(text), _) => (text, AUDIO_MODE_ENVIRONMENT_VARIABLE),
		(None, Some(text)) => (text, "audio.mode"),
		(None, None) => {
			return ModeChoice {
				mode: AudioMode::Off,
				note: None,
			};
		}
	};
	match AudioMode::parse(text) {
		Some(mode) => ModeChoice {
			mode,
			note: None,
		},
		None => ModeChoice {
			mode: AudioMode::Off,
			note: Some(format!(
				"{source} is \"{text}\", which is not an audio mode; running silent"
			)),
		},
	}
}

/// What the program tells the audio side at start.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AudioSettings {
	/// How sound is made.
	pub mode: AudioMode,
	/// The folder holding the FMOD libraries (`audio.fmod_dir`; default `<install>/natives`). Needed by every mode that uses FMOD.
	pub natives_dir: Option<PathBuf>,
}

impl AudioSettings {
	/// Settings from the `audio.mode` text of the settings file and the process environment.
	pub fn from_setting_and_environment(
		setting: Option<&str>,
		natives_dir: Option<PathBuf>,
	) -> (AudioSettings, Option<String>) {
		let variable = std::env::var(AUDIO_MODE_ENVIRONMENT_VARIABLE).ok();
		let choice = resolve_mode(setting, variable.as_deref());
		(
			AudioSettings {
				mode: choice.mode,
				natives_dir,
			},
			choice.note,
		)
	}
}

/// A backend, and the story of how it came to be this one.
pub struct OpenedBackend {
	/// The backend to use.
	pub backend: Box<dyn SoundBackend>,
	/// What was asked for.
	pub asked: AudioMode,
	/// Why the backend is quieter than asked, one line per step that failed; empty when all went as asked.
	pub notes: Vec<String>,
}

/// Opens the backend the settings ask for. Never fails: a mode that cannot start becomes the next quieter one, down to
/// [`Silent`].
pub fn open_backend(settings: &AudioSettings) -> OpenedBackend {
	let mut notes = Vec::new();
	let backend = try_open(settings, &mut notes).unwrap_or_else(|| Box::new(Silent::default()));
	OpenedBackend {
		backend,
		asked: settings.mode,
		notes,
	}
}

fn try_open(
	settings: &AudioSettings,
	notes: &mut Vec<String>,
) -> Option<Box<dyn SoundBackend>> {
	match settings.mode {
		AudioMode::Off => None,
		AudioMode::NoSound => open_fmod(settings, FmodOutput::NoSoundNonRealTime, notes),
		AudioMode::NoSoundRealTime => open_fmod(settings, FmodOutput::NoSound, notes),
		AudioMode::Live => open_fmod(settings, FmodOutput::Device, notes),
		AudioMode::Fallback => {
			notes.push("the fallback mixer is not built yet; running silent".to_owned());
			None
		}
		AudioMode::Auto => {
			let live = open_fmod(settings, FmodOutput::Device, notes);
			if live.is_none() {
				notes.push("auto: FMOD did not start, and the fallback mixer is not built yet; running silent".to_owned());
			}
			live
		}
	}
}

fn open_fmod(
	settings: &AudioSettings,
	output: FmodOutput,
	notes: &mut Vec<String>,
) -> Option<Box<dyn SoundBackend>> {
	let Some(natives_dir) = settings.natives_dir.clone() else {
		notes.push("audio.fmod_dir is not set, so FMOD cannot be found".to_owned());
		return None;
	};
	match FmodBackend::start(&FmodSettings {
		natives_dir,
		output,
		trace_file: std::env::var_os(TRACE_FILE_ENVIRONMENT_VARIABLE).map(PathBuf::from),
	}) {
		Ok(backend) => Some(Box::new(backend)),
		Err(error) => {
			notes.push(format!("FMOD did not start: {error}"));
			None
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::logic::sound_backend::BackendKind;

	#[test]
	fn mode_texts_parse_in_any_letter_case() {
		assert_eq!(AudioMode::parse(" NoSound "), Some(AudioMode::NoSound));
		assert_eq!(AudioMode::parse("auto"), Some(AudioMode::Auto));
		assert_eq!(AudioMode::parse("loud"), None);
		for mode in [
			AudioMode::Off,
			AudioMode::NoSound,
			AudioMode::NoSoundRealTime,
			AudioMode::Live,
			AudioMode::Fallback,
			AudioMode::Auto,
		] {
			assert_eq!(AudioMode::parse(mode.name()), Some(mode));
		}
	}

	#[test]
	fn with_nothing_set_the_mode_is_off() {
		assert_eq!(
			resolve_mode(None, None),
			ModeChoice {
				mode: AudioMode::Off,
				note: None
			}
		);
		assert_eq!(AudioSettings::default().mode, AudioMode::Off);
	}

	#[test]
	fn the_environment_variable_wins_over_the_setting() {
		assert_eq!(resolve_mode(Some("live"), Some("nosound")).mode, AudioMode::NoSound);
		assert_eq!(resolve_mode(Some("live"), Some("off")).mode, AudioMode::Off);
		assert_eq!(resolve_mode(Some("auto"), None).mode, AudioMode::Auto);
	}

	#[test]
	fn a_text_that_names_no_mode_runs_silent_and_says_so() {
		let choice = resolve_mode(Some("auto"), Some("loud"));
		assert_eq!(choice.mode, AudioMode::Off);
		assert!(choice.note.unwrap().contains("PZR_AUDIO"));
	}

	#[test]
	fn off_opens_the_silent_backend() {
		let opened = open_backend(&AudioSettings::default());
		assert_eq!(opened.backend.info().kind, BackendKind::Silent);
		assert!(opened.notes.is_empty());
	}

	#[test]
	fn a_mode_that_needs_fmod_but_finds_none_runs_silent_and_says_why() {
		// Nothing here can make sound: the folder does not exist, so no library is opened.
		let missing = PathBuf::from("/nonexistent/pzr-audio-test/natives");
		for mode in [
			AudioMode::NoSound,
			AudioMode::NoSoundRealTime,
			AudioMode::Live,
			AudioMode::Auto,
			AudioMode::Fallback,
		] {
			let settings = AudioSettings {
				mode,
				natives_dir: Some(missing.clone()),
			};
			let opened = open_backend(&settings);
			assert_eq!(opened.backend.info().kind, BackendKind::Silent, "{mode:?}");
			assert!(!opened.notes.is_empty(), "{mode:?}");
		}
		let no_folder = AudioSettings {
			mode: AudioMode::NoSound,
			natives_dir: None,
		};
		assert!(open_backend(&no_folder).notes[0].contains("audio.fmod_dir"));
	}
}
