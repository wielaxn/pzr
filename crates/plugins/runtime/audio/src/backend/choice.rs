//! The audio mode a run asks for, worked out from the settings file text, the command-line pairs and `PZR_AUDIO` (the variable wins).
//!
//! **Silence is the default.** With nothing written down the mode is `off` and the backend is `Silent`: no library is opened and
//! nothing reaches a sound device. `live` and `auto` open the player's device and are reached only by writing them in the settings
//! file or on the command line, and `PZR_AUDIO` (which every tool and harness sets to `nosound`) overrides both.

use std::path::{Path, PathBuf};

use crate::backend::mode::{AUDIO_MODE_ENVIRONMENT_VARIABLE, AudioSettings, resolve_mode};
use crate::logic::banks::natives_folder;

/// What the settings and the variable chose.
#[derive(Debug, Clone, PartialEq)]
pub struct AudioChoice {
	/// The mode and the FMOD folder for `open_backend`.
	pub settings: AudioSettings,
	/// The master volume, 0 to 1.
	pub master_volume: f32,
	/// Anything worth telling the owner about how the choice was made.
	pub notes: Vec<String>,
}

/// Chooses the audio mode from the settings file text, the command-line `key=value` pairs and the value of `PZR_AUDIO`
/// (the variable wins). `install` is where the default FMOD folder is.
pub fn audio_choice(
	settings_file: Option<&str>,
	pairs: &[String],
	variable: Option<&str>,
	install: &Path,
) -> Result<AudioChoice, String> {
	let resolved = pz_settings::load_audio(settings_file, pairs).map_err(|e| e.to_string())?;
	let choice = resolve_mode(Some(&resolved.mode.value), variable);
	let natives_dir = match resolved.fmod_dir.value {
		Some(dir) => PathBuf::from(dir),
		None => natives_folder(install),
	};
	Ok(AudioChoice {
		settings: AudioSettings {
			mode: choice.mode,
			natives_dir: Some(natives_dir),
		},
		master_volume: resolved.master_volume.value,
		notes: choice.note.into_iter().collect(),
	})
}

/// The value of `PZR_AUDIO` in this process.
pub fn audio_variable() -> Option<String> {
	std::env::var(AUDIO_MODE_ENVIRONMENT_VARIABLE).ok()
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::backend::mode::AudioMode;

	const INSTALL: &str = "/game";

	fn choice(
		file: Option<&str>,
		pairs: &[&str],
		variable: Option<&str>,
	) -> AudioChoice {
		let pairs: Vec<String> = pairs.iter().map(|p| (*p).to_owned()).collect();
		audio_choice(file, &pairs, variable, Path::new(INSTALL)).unwrap()
	}

	#[test]
	fn with_nothing_written_down_and_no_variable_the_choice_is_silent() {
		let chosen = choice(None, &[], None);
		assert_eq!(chosen.settings.mode, AudioMode::Off);
		assert_eq!(chosen.master_volume, 1.0);
		assert!(chosen.notes.is_empty());
	}

	#[test]
	fn the_variable_wins_over_the_file_and_the_command_line() {
		let file = "[audio]\nmode = \"live\"\n";
		assert_eq!(choice(Some(file), &[], Some("nosound")).settings.mode, AudioMode::NoSound);
		assert_eq!(
			choice(Some(file), &["audio.mode=auto"], Some("off")).settings.mode,
			AudioMode::Off
		);
		// Only the explicit setting reaches the player's device.
		assert_eq!(choice(Some(file), &[], None).settings.mode, AudioMode::Live);
		assert_eq!(choice(None, &["audio.mode=auto"], None).settings.mode, AudioMode::Auto);
	}

	#[test]
	fn the_fmod_folder_defaults_to_the_install_and_the_settings_can_move_it() {
		assert_eq!(
			choice(None, &[], None).settings.natives_dir,
			Some(PathBuf::from("/game/natives"))
		);
		let moved = choice(None, &["audio.fmod_dir=/elsewhere"], None);
		assert_eq!(moved.settings.natives_dir, Some(PathBuf::from("/elsewhere")));
	}

	#[test]
	fn a_variable_that_names_no_mode_runs_silent_and_says_so() {
		let chosen = choice(None, &[], Some("loud"));
		assert_eq!(chosen.settings.mode, AudioMode::Off);
		assert_eq!(chosen.notes.len(), 1);
	}

	#[test]
	fn a_bad_setting_is_an_error_not_sound() {
		let pairs = vec!["audio.mode=loud".to_owned()];
		assert!(audio_choice(None, &pairs, None, Path::new(INSTALL)).is_err());
	}
}
