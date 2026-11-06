//! The client's sound: the one place that picks the backend from the settings and `PZR_AUDIO`, starts it with the client,
//! feeds it every frame, and shuts it down without ever hanging the exit (docs/design/audio.md, tasks A7 and A12).
//!
//! **Silence is the default.** With nothing written down the mode is `off` and the backend is `Silent`: no library is
//! opened and nothing reaches a sound device. `live` and `auto` open the player's device and are reached only by writing
//! them in the settings file or on the command line, and `PZR_AUDIO` (which every tool and harness sets to `nosound`)
//! overrides both.
//!
//! - [`audio_choice`]: settings text and variable to the mode and folders.
//! - [`ClientAudio`]: the running backend, the per-frame update, the listeners, pause on focus loss, shutdown.

use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Duration;

use pz_audio::mode::AUDIO_MODE_ENVIRONMENT_VARIABLE;
use pz_audio::{
	AudioMode, AudioSettings, BackendKind, FrameInfo, LocalPlayerId, Pose, SoundBackend,
	bank_paths, natives_folder, open_backend, resolve_mode,
};

use crate::credits::FMOD_CREDIT;

/// How long the client waits for the backend to stop before it gives up and leaves it running behind. A hung FMOD call
/// must not keep the client from exiting.
pub const SHUTDOWN_TIMEOUT: Duration = Duration::from_secs(5);

/// How many local players the client has listeners for until split screen exists.
const LOCAL_PLAYERS: u8 = 1;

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

/// What starting the audio side came to, for the run report.
#[derive(Debug, Clone, PartialEq)]
pub struct AudioReport {
	/// The mode that was asked for.
	pub asked: AudioMode,
	/// The backend that runs.
	pub backend: BackendKind,
	/// Why the backend is quieter than asked, and other notes.
	pub notes: Vec<String>,
	/// Banks that loaded (0 for a backend that reads none).
	pub banks_loaded: usize,
	/// Events the loaded banks hold.
	pub events: usize,
}

/// The sound of the running client.
pub struct ClientAudio {
	backend: Option<Box<dyn SoundBackend>>,
	report: AudioReport,
	paused_for_focus: bool,
}

impl ClientAudio {
	/// Opens the backend the choice asks for, loads the banks when it is FMOD, and sets the volume and the listeners.
	/// Never fails: a mode that cannot start becomes the next quieter one, down to silent.
	pub fn start(choice: &AudioChoice, install: &Path) -> ClientAudio {
		let opened = open_backend(&choice.settings);
		let mut notes = choice.notes.clone();
		notes.extend(opened.notes);
		let mut backend = opened.backend;
		let kind = backend.info().kind;
		let (banks_loaded, events) = if kind == BackendKind::Fmod {
			let loaded = backend.load_banks(&bank_paths(install));
			notes.extend(loaded.banks.iter().filter_map(|bank| bank.error.clone()));
			(loaded.loaded_count(), loaded.counts.events)
		} else {
			(0, 0)
		};
		backend.set_master_volume(choice.master_volume);
		backend.set_listener_count(LOCAL_PLAYERS);
		if kind == BackendKind::Fmod {
			eprintln!("{FMOD_CREDIT}");
		}
		ClientAudio {
			backend: Some(backend),
			report: AudioReport {
				asked: opened.asked,
				backend: kind,
				notes,
				banks_loaded,
				events,
			},
			paused_for_focus: false,
		}
	}

	/// What starting came to.
	pub fn report(&self) -> &AudioReport {
		&self.report
	}

	/// Once per client frame, with the real time since the previous frame.
	pub fn update(&mut self, elapsed: Duration) {
		let elapsed_ms = u32::try_from(elapsed.as_millis()).unwrap_or(u32::MAX);
		if let Some(backend) = &mut self.backend {
			backend.update(FrameInfo { elapsed_ms });
		}
	}

	/// Moves the listener of a local player (where the player's camera is).
	pub fn set_listener(&mut self, player: LocalPlayerId, pose: Pose) {
		if let Some(backend) = &mut self.backend {
			backend.set_listener(player, pose);
		}
	}

	/// The window lost focus: everything pauses until it is back.
	pub fn focus_lost(&mut self) {
		self.set_paused_for_focus(true);
	}

	/// The window has focus again.
	pub fn focus_gained(&mut self) {
		self.set_paused_for_focus(false);
	}

	fn set_paused_for_focus(&mut self, paused: bool) {
		if self.paused_for_focus == paused {
			return;
		}
		self.paused_for_focus = paused;
		if let Some(backend) = &mut self.backend {
			backend.pause(paused);
		}
	}

	/// Whether the sound is paused because the window lost focus.
	pub fn is_paused_for_focus(&self) -> bool {
		self.paused_for_focus
	}

	/// Stops the backend, waiting at most `timeout`. True when it stopped in time; false when it was left running behind
	/// (a stuck FMOD call), which does not stop the client from exiting. Later calls do nothing.
	pub fn shutdown(&mut self, timeout: Duration) -> bool {
		let Some(mut backend) = self.backend.take() else {
			return true;
		};
		finishes_within(timeout, move || {
			backend.shutdown();
		})
	}
}

impl Drop for ClientAudio {
	fn drop(&mut self) {
		if !self.shutdown(SHUTDOWN_TIMEOUT) {
			eprintln!(
				"pz-client: the sound backend did not stop within {} s; leaving it",
				SHUTDOWN_TIMEOUT.as_secs()
			);
		}
	}
}

/// Runs `work` on its own thread and waits at most `timeout` for it. A thread that is still busy afterwards is left
/// behind: it ends with the process.
fn finishes_within(timeout: Duration, work: impl FnOnce() + Send + 'static) -> bool {
	let (done, finished) = mpsc::channel();
	let spawned = std::thread::Builder::new()
		.name("pz-audio-shutdown".to_owned())
		.spawn(move || {
			work();
			let _ = done.send(());
		});
	spawned.is_ok() && finished.recv_timeout(timeout).is_ok()
}

#[cfg(test)]
mod tests {
	use std::time::Instant;

	use super::*;

	const INSTALL: &str = "/game";

	fn choice(file: Option<&str>, pairs: &[&str], variable: Option<&str>) -> AudioChoice {
		let pairs: Vec<String> = pairs.iter().map(|p| (*p).to_owned()).collect();
		audio_choice(file, &pairs, variable, Path::new(INSTALL)).unwrap()
	}

	#[test]
	fn with_nothing_written_down_and_no_variable_the_client_is_silent() {
		let chosen = choice(None, &[], None);
		assert_eq!(chosen.settings.mode, AudioMode::Off);
		assert_eq!(chosen.master_volume, 1.0);
		let audio = ClientAudio::start(&chosen, Path::new(INSTALL));
		assert_eq!(audio.report().backend, BackendKind::Silent);
		assert!(audio.report().notes.is_empty());
	}

	#[test]
	fn the_variable_wins_over_the_file_and_the_command_line() {
		let file = "[audio]\nmode = \"live\"\n";
		assert_eq!(
			choice(Some(file), &[], Some("nosound")).settings.mode,
			AudioMode::NoSound
		);
		assert_eq!(
			choice(Some(file), &["audio.mode=auto"], Some("off"))
				.settings
				.mode,
			AudioMode::Off
		);
		// Only the explicit setting reaches the player's device.
		assert_eq!(choice(Some(file), &[], None).settings.mode, AudioMode::Live);
		assert_eq!(
			choice(None, &["audio.mode=auto"], None).settings.mode,
			AudioMode::Auto
		);
	}

	#[test]
	fn the_fmod_folder_defaults_to_the_install_and_the_settings_can_move_it() {
		assert_eq!(
			choice(None, &[], None).settings.natives_dir,
			Some(PathBuf::from("/game/natives"))
		);
		let moved = choice(None, &["audio.fmod_dir=/elsewhere"], None);
		assert_eq!(
			moved.settings.natives_dir,
			Some(PathBuf::from("/elsewhere"))
		);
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

	#[test]
	fn a_mode_that_needs_fmod_but_finds_none_runs_silent_and_says_why() {
		let mut chosen = choice(None, &["audio.mode=nosound"], None);
		chosen.settings.natives_dir = Some(PathBuf::from("/nonexistent/pzr-client-test/natives"));
		let audio = ClientAudio::start(&chosen, Path::new(INSTALL));
		assert_eq!(audio.report().asked, AudioMode::NoSound);
		assert_eq!(audio.report().backend, BackendKind::Silent);
		assert!(!audio.report().notes.is_empty());
	}

	#[test]
	fn losing_focus_pauses_once_and_gaining_it_resumes() {
		let mut audio = ClientAudio::start(&choice(None, &[], None), Path::new(INSTALL));
		audio.focus_lost();
		audio.focus_lost();
		assert!(audio.is_paused_for_focus());
		audio.focus_gained();
		assert!(!audio.is_paused_for_focus());
		audio.update(Duration::from_millis(16));
		audio.set_listener(LocalPlayerId::FIRST, Pose::at(1.0, 2.0, 0.0));
	}

	#[test]
	fn a_shutdown_that_stops_in_time_is_clean_and_one_that_hangs_is_left_behind() {
		assert!(finishes_within(Duration::from_secs(5), || {}));
		let started = Instant::now();
		let hung = finishes_within(Duration::from_millis(100), || {
			std::thread::sleep(Duration::from_secs(3));
		});
		assert!(!hung);
		assert!(started.elapsed() < Duration::from_secs(2));
	}

	#[test]
	fn shutting_down_twice_is_harmless() {
		let mut audio = ClientAudio::start(&choice(None, &[], None), Path::new(INSTALL));
		assert!(audio.shutdown(Duration::from_secs(1)));
		assert!(audio.shutdown(Duration::from_secs(1)));
		audio.update(Duration::from_millis(16));
	}
}
