//! A program's sound start-up: the backend is chosen from the settings and `PZR_AUDIO` and run by the plugin's [`AudioDevice`].
//!
//! **Silence is the default.** With nothing written down the mode is `off` and the backend is `Silent`: nothing reaches a sound
//! device. `PZR_AUDIO` (which every tool and harness sets to `nosound`) overrides the settings (docs/design/audio.md).

use std::path::Path;
use std::time::Duration;

use pz_core::LocalPlayerId;

use crate::backend::choice::{audio_choice, audio_variable};
use crate::ecs::resources::audio_device::{AudioDevice, AudioReport};
use crate::logic::credits::FMOD_CREDIT;
use crate::logic::pose::Pose;
use crate::logic::sound_backend::{BackendKind, SoundBackend};

/// Chooses and starts the sound from the settings file, the `--set` pairs and `PZR_AUDIO`. Silent unless they say otherwise. Prints what
/// was asked and what runs, and the FMOD credit when FMOD runs.
pub fn start_audio(
	settings_file: Option<&Path>,
	pairs: &[String],
	install: &Path,
) -> Result<AudioDevice, String> {
	let (backend, report) = start_audio_parts(settings_file, pairs, install)?;
	Ok(AudioDevice::from_backend(backend, report))
}

/// What [`start_audio`] makes before it is put in a device, for a program that shares the backend with the interface's Lua. The same
/// choice, the same notes on the terminal.
pub fn start_audio_parts(
	settings_file: Option<&Path>,
	pairs: &[String],
	install: &Path,
) -> Result<(Box<dyn SoundBackend>, AudioReport), String> {
	let file_text = match settings_file {
		Some(path) => Some(
			std::fs::read_to_string(path)
				.map_err(|e| format!("cannot read {}: {e}", path.display()))?,
		),
		None => None,
	};
	let choice = audio_choice(file_text.as_deref(), pairs, audio_variable().as_deref(), install)?;
	let (backend, report) = AudioDevice::start_parts(&choice, install);
	for note in &report.notes {
		eprintln!("audio: {note}");
	}
	eprintln!("audio: asked {}, running {:?}", report.asked.name(), report.backend);
	if report.backend == BackendKind::Fmod {
		eprintln!("{FMOD_CREDIT}");
	}
	Ok((backend, report))
}

/// The sound's work for one frame: the listener of the first player sits at `at` (x and y in squares, and the level), and the backend
/// gets the time.
pub fn update_audio(
	audio: &mut AudioDevice,
	at: (f64, f64, f64),
	elapsed: Duration,
) {
	audio.set_listener(LocalPlayerId::FIRST, Pose::at(at.0 as f32, at.1 as f32, at.2 as f32));
	audio.update(u32::try_from(elapsed.as_millis()).unwrap_or(u32::MAX));
}
