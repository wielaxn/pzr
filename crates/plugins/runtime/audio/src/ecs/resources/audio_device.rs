//! The sound backend the game runs on, with how it was opened: the one place that starts it, steps it, and shuts it down without
//! ever hanging the exit (docs/design/audio.md, tasks A7 and A12).
//!
//! **Silence is the default.** [`AudioDevice::silent`] and a choice of mode `off` give the `Silent` backend: no library is opened and
//! nothing reaches a sound device.

use std::path::Path;
use std::sync::mpsc;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use pz_core::LocalPlayerId;

use crate::backend::choice::AudioChoice;
use crate::backend::mode::{AudioMode, open_backend};
use crate::backend::silent::Silent;
use crate::logic::banks::game_bank_paths;
use crate::logic::pose::Pose;
use crate::logic::sound_backend::{BackendKind, FrameInfo, SoundBackend};

/// How long the game waits for the backend to stop before it gives up and leaves it running behind. A hung FMOD call must not keep
/// the game from exiting.
pub const SHUTDOWN_TIMEOUT: Duration = Duration::from_secs(5);

/// The master volume the stock runs at, and so the one nothing is sent for.
const FULL_MASTER_VOLUME: f32 = 1.0;

/// How many local players there are listeners for until split screen exists.
pub const LOCAL_PLAYERS: u8 = 1;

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

/// The sound of the running game: a backend behind a lock (a resource is shared between threads, the backend is only sent), the
/// report of how it started, and whether it is paused for lost focus.
pub struct AudioDevice {
	backend: Mutex<Option<Box<dyn SoundBackend>>>,
	report: AudioReport,
	paused_for_focus: bool,
}

impl AudioDevice {
	/// Opens the backend the choice asks for, loads the banks when it is FMOD, and sets the volume and the listeners. Never fails: a
	/// mode that cannot start becomes the next quieter one, down to silent.
	pub fn start(
		choice: &AudioChoice,
		install: &Path,
	) -> AudioDevice {
		let (backend, report) = AudioDevice::start_parts(choice, install);
		AudioDevice::from_backend(backend, report)
	}

	/// What [`AudioDevice::start`] makes, before it is put in a device: for a program that shares the backend with another holder (the
	/// interface's Lua plays on it as well).
	pub fn start_parts(
		choice: &AudioChoice,
		install: &Path,
	) -> (Box<dyn SoundBackend>, AudioReport) {
		let opened = open_backend(&choice.settings);
		let mut notes = choice.notes.clone();
		notes.extend(opened.notes);
		let mut backend = opened.backend;
		let kind = backend.info().kind;
		let (banks_loaded, events) = if kind == BackendKind::Fmod {
			let loaded = backend.load_banks(&game_bank_paths(install));
			notes.extend(loaded.banks.iter().filter_map(|bank| bank.error.clone()));
			backend.prepare_mix();
			(loaded.loaded_count(), loaded.counts.events)
		} else {
			(0, 0)
		};
		// The stock sets no master volume; one is sent only when the setting `audio.master_volume` moved it from full.
		if choice.master_volume != FULL_MASTER_VOLUME {
			backend.set_master_volume(choice.master_volume);
		}
		backend.set_listener_count(LOCAL_PLAYERS);
		let report = AudioReport {
			asked: opened.asked,
			backend: kind,
			notes,
			banks_loaded,
			events,
		};
		(backend, report)
	}

	/// A device on the silent backend that reads nothing and makes no sound.
	pub fn silent() -> AudioDevice {
		let report = AudioReport {
			asked: AudioMode::Off,
			backend: BackendKind::Silent,
			notes: Vec::new(),
			banks_loaded: 0,
			events: 0,
		};
		let mut backend = Silent::default();
		backend.set_listener_count(LOCAL_PLAYERS);
		AudioDevice::from_backend(Box::new(backend), report)
	}

	/// A device on a backend the caller opened (tests, the call-trace probes).
	pub fn from_backend(
		backend: Box<dyn SoundBackend>,
		report: AudioReport,
	) -> AudioDevice {
		AudioDevice {
			backend: Mutex::new(Some(backend)),
			report,
			paused_for_focus: false,
		}
	}

	/// What starting came to.
	pub fn report(&self) -> &AudioReport {
		&self.report
	}

	/// Starts the one music instance of the session (spec/audio/ui.md UA4). Only a program that has music to play calls it (the menu does); the
	/// viewer windows start none.
	pub fn start_music(&mut self) {
		if let Some(backend) = self.backend() {
			backend.start_music();
		}
	}

	/// The running backend, for the calls that need its answer at once (the Lua calls that hand back a sound id); none after the
	/// shutdown.
	pub fn backend(&mut self) -> Option<&mut (dyn SoundBackend + '_)> {
		let slot = self.backend.get_mut().unwrap_or_else(PoisonError::into_inner);
		match slot {
			Some(backend) => Some(&mut **backend),
			None => None,
		}
	}

	/// Once per update, with the real time since the previous one.
	pub fn update(
		&mut self,
		elapsed_ms: u32,
	) {
		if let Some(backend) = self.backend() {
			backend.update(FrameInfo {
				elapsed_ms,
			});
		}
	}

	/// Moves the listener of a local player (where the player's camera is).
	pub fn set_listener(
		&mut self,
		player: LocalPlayerId,
		pose: Pose,
	) {
		if let Some(backend) = self.backend() {
			backend.set_listener(player, pose);
		}
	}

	/// The window lost or regained focus: everything pauses until it is back. Saying the same thing twice pauses once.
	pub fn pause_for_focus(
		&mut self,
		paused: bool,
	) {
		if self.paused_for_focus == paused {
			return;
		}
		self.paused_for_focus = paused;
		if let Some(backend) = self.backend() {
			backend.pause(paused);
		}
	}

	/// Whether the sound is paused because the window lost focus.
	pub fn is_paused_for_focus(&self) -> bool {
		self.paused_for_focus
	}

	/// Stops the backend, waiting at most `timeout`. True when it stopped in time; false when it was left running behind (a stuck
	/// FMOD call), which does not stop the game from exiting. Later calls do nothing.
	pub fn shutdown(
		&mut self,
		timeout: Duration,
	) -> bool {
		let slot = self.backend.get_mut().unwrap_or_else(PoisonError::into_inner);
		let Some(mut backend) = slot.take() else {
			return true;
		};
		finishes_within(timeout, move || {
			backend.shutdown();
		})
	}
}

impl Drop for AudioDevice {
	fn drop(&mut self) {
		if !self.shutdown(SHUTDOWN_TIMEOUT) {
			eprintln!(
				"pz-audio: the sound backend did not stop within {} s; leaving it",
				SHUTDOWN_TIMEOUT.as_secs()
			);
		}
	}
}

/// Runs `work` on its own thread and waits at most `timeout` for it. A thread that is still busy afterwards is left behind: it ends
/// with the process.
fn finishes_within(
	timeout: Duration,
	work: impl FnOnce() + Send + 'static,
) -> bool {
	let (done, finished) = mpsc::channel();
	let spawned =
		std::thread::Builder::new().name("pz-audio-shutdown".to_owned()).spawn(move || {
			work();
			let _ = done.send(());
		});
	spawned.is_ok() && finished.recv_timeout(timeout).is_ok()
}

#[cfg(test)]
mod tests {
	use std::path::PathBuf;
	use std::time::Instant;

	use super::*;
	use crate::backend::choice::audio_choice;

	const INSTALL: &str = "/game";

	fn choice(pairs: &[&str]) -> AudioChoice {
		let pairs: Vec<String> = pairs.iter().map(|p| (*p).to_owned()).collect();
		audio_choice(None, &pairs, None, Path::new(INSTALL)).unwrap()
	}

	#[test]
	fn with_nothing_written_down_the_device_asks_for_auto_and_runs_silent_without_an_install() {
		let device = AudioDevice::start(&choice(&[]), Path::new(INSTALL));
		assert_eq!(device.report().asked, AudioMode::Auto);
		assert_eq!(device.report().backend, BackendKind::Silent);
	}

	#[test]
	fn a_mode_that_needs_fmod_but_finds_none_runs_silent_and_says_why() {
		let mut chosen = choice(&["audio.mode=nosound"]);
		chosen.settings.natives_dir = Some(PathBuf::from("/nonexistent/pzr-audio-test/natives"));
		let device = AudioDevice::start(&chosen, Path::new(INSTALL));
		assert_eq!(device.report().asked, AudioMode::NoSound);
		assert_eq!(device.report().backend, BackendKind::Silent);
		assert!(!device.report().notes.is_empty());
	}

	#[test]
	fn losing_focus_pauses_once_and_gaining_it_resumes() {
		let mut device = AudioDevice::silent();
		device.pause_for_focus(true);
		device.pause_for_focus(true);
		assert!(device.is_paused_for_focus());
		device.pause_for_focus(false);
		assert!(!device.is_paused_for_focus());
		device.update(16);
		device.set_listener(LocalPlayerId::FIRST, Pose::at(1.0, 2.0, 0.0));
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
		let mut device = AudioDevice::silent();
		assert!(device.shutdown(Duration::from_secs(1)));
		assert!(device.shutdown(Duration::from_secs(1)));
		device.update(16);
		assert!(device.backend().is_none());
	}
}
