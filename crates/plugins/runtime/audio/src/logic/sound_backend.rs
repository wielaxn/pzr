//! The interface the rest of the program calls to make sound, and the plain data that goes through it.
//!
//! Every call is a request: it returns at once and the backend does the work when it can (docs/design/audio.md, section 4).
//! Audio never writes simulation state and the simulation never waits on it.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use pz_core::LocalPlayerId;

use crate::logic::catalogue::{CatalogueCounts, EventCatalogue, EventInfo};
use crate::logic::ids::SoundId;
use crate::logic::music::MusicMarker;
use crate::logic::pose::Pose;

/// Where a sound is heard from.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Placement {
	/// On the screen, not in the world (interface clicks, music): no position.
	Screen,
	/// At a place in the world; louder and panned by how far and in which direction the listener is.
	World(Pose),
}

/// How a sound ends when it is asked to stop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StopMode {
	/// Let the sound fade out the way its event is authored to.
	Fade,
	/// Cut it off now.
	Immediate,
}

/// Which backend is running.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackendKind {
	/// Accepts every call and makes no sound.
	Silent,
	/// Silent, and keeps a log of the calls it got.
	Recording,
	/// The user's installed FMOD libraries.
	Fmod,
}

/// What the FMOD libraries were asked to do with the sound they mix.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FmodOutput {
	/// No sound device is opened; the mixer runs as fast as it is updated. Tests and harnesses.
	NoSoundNonRealTime,
	/// No sound device is opened; the mixer keeps real-time pace.
	NoSound,
	/// The platform's default sound device. Only when the owner's settings ask for it.
	Device,
}

/// What a running backend can say about itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackendInfo {
	/// Which backend.
	pub kind: BackendKind,
	/// Only for [`BackendKind::Fmod`]: the library and its output.
	pub fmod: Option<FmodInfo>,
}

/// The FMOD library behind a [`BackendKind::Fmod`] backend.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FmodInfo {
	/// The library's version as the library reports it: `major.minor.patch` such as `2.03.09`.
	pub version: String,
	/// The library's build number.
	pub build: u32,
	/// The output it was started with.
	pub output: FmodOutput,
}

/// How one bank file fared.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BankLoad {
	/// The file that was asked for.
	pub path: PathBuf,
	/// Why it did not load; none when it did.
	pub error: Option<String>,
}

/// The result of loading the sound banks.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BankReport {
	/// One row per file asked for, in order.
	pub banks: Vec<BankLoad>,
	/// What the loaded banks hold.
	pub counts: CatalogueCounts,
}

impl BankReport {
	/// A report in which no file was read, for a backend that does not read banks.
	pub fn nothing_loaded(
		paths: &[PathBuf],
		reason: &str,
	) -> BankReport {
		let banks = paths
			.iter()
			.map(|path| BankLoad {
				path: path.clone(),
				error: Some(reason.to_owned()),
			})
			.collect();
		BankReport {
			banks,
			counts: CatalogueCounts::default(),
		}
	}

	/// How many files loaded.
	pub fn loaded_count(&self) -> usize {
		self.banks.iter().filter(|bank| bank.error.is_none()).count()
	}
}

/// What one client frame tells the audio side.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameInfo {
	/// Real time since the previous frame, in milliseconds.
	pub elapsed_ms: u32,
}

/// Makes sound. One trait for every backend, so the rest of the program never learns which one runs.
///
/// A backend can be handed to another thread whole (`Send`), which is how the client shuts a stuck one down without
/// waiting for it forever.
pub trait SoundBackend: Send {
	/// Which backend this is and what it runs on.
	fn info(&self) -> BackendInfo;

	/// Loads sound banks, the strings bank first. Meant for start-up: the FMOD backend waits for the answer.
	fn load_banks(
		&mut self,
		paths: &[PathBuf],
	) -> BankReport;

	/// The events the loaded banks hold. Empty for a backend that loaded none.
	fn catalogue(&self) -> Arc<EventCatalogue>;

	/// What is known about an event given by its path (`event:/UI/Click`).
	fn event_info(
		&self,
		path: &str,
	) -> Option<EventInfo> {
		self.catalogue().event(path).cloned()
	}

	/// Whether the loaded banks hold an event with this path.
	fn event_exists(
		&self,
		path: &str,
	) -> bool {
		self.catalogue().event(path).is_some()
	}

	/// Once per client frame: lets the backend move time forward and report sounds that ended.
	fn update(
		&mut self,
		frame: FrameInfo,
	);

	/// Stops everything and lets go of the libraries. Calls after this do nothing.
	fn shutdown(&mut self);

	/// How many listeners there are: one per local player.
	fn set_listener_count(
		&mut self,
		count: u8,
	);

	/// Moves the listener of a local player.
	fn set_listener(
		&mut self,
		player: LocalPlayerId,
		pose: Pose,
	);

	/// Starts an event with its first parameter values. The returned id is valid at once, even if the sound has not started
	/// yet; an event the banks do not hold plays nothing but still gets an id that soon reports "not playing".
	fn play(
		&mut self,
		event: &str,
		placement: Placement,
		parameters: &[(&str, f32)],
	) -> SoundId;

	/// Stops a sound.
	fn stop(
		&mut self,
		id: SoundId,
		mode: StopMode,
	);

	/// Moves a playing sound.
	fn set_pose(
		&mut self,
		id: SoundId,
		pose: Pose,
	);

	/// Sets one parameter of a playing sound.
	fn set_parameter(
		&mut self,
		id: SoundId,
		name: &str,
		value: f32,
	);

	/// Sets the volume of a playing sound, 0 (silent) and up.
	fn set_volume(
		&mut self,
		id: SoundId,
		volume: f32,
	);

	/// Sets the pitch of a playing sound, 1 for the authored pitch.
	fn set_pitch(
		&mut self,
		id: SoundId,
		pitch: f32,
	);

	/// Jumps a playing sound to a time in its timeline, in milliseconds.
	fn set_timeline(
		&mut self,
		id: SoundId,
		milliseconds: u32,
	);

	/// Lets a sound that waits at a sustain point go on.
	fn key_off(
		&mut self,
		id: SoundId,
	);

	/// Whether the sound is still playing (an id that was never handed out, or has ended, is not).
	fn is_playing(
		&self,
		id: SoundId,
	) -> bool;

	/// Sets a parameter that every event shares (weather, time of day, season, zone, room, music state).
	fn set_global(
		&mut self,
		name: &str,
		value: f32,
	);

	/// Sets a user-volume handle of the mix (`vca:/Settings_Music`).
	fn set_vca(
		&mut self,
		path: &str,
		volume: f32,
	);

	/// Sets the volume of a bus of the mix (`bus:/InGame`).
	fn set_bus_volume(
		&mut self,
		path: &str,
		volume: f32,
	);

	/// Sets the master volume, 0 (silent) to 1 (full); other numbers are clamped.
	fn set_master_volume(
		&mut self,
		volume: f32,
	);

	/// Pauses or resumes everything that plays.
	fn pause(
		&mut self,
		paused: bool,
	);

	/// Makes the channel group the game's own sounds are paused with (`InGameNonBank`). Once, at start, after the banks.
	fn prepare_mix(&mut self) {}

	/// Starts the one music instance for the session: the eight global music parameters at 0, then the event with its marker callback
	/// (spec/audio/ui.md UA4). Once; calling it again starts nothing more.
	fn start_music(&mut self) {}

	/// The timeline markers the music event passed since the last call.
	fn take_music_markers(&mut self) -> Vec<MusicMarker> {
		Vec::new()
	}

	/// Pauses or resumes the game's own sound: the in-game bus and the game's channel group; the music, the interface and voice chat go on
	/// (spec/audio/ui.md UA22).
	fn pause_game_sound(
		&mut self,
		_paused: bool,
	) {
	}

	/// Writes a scenario step into the call trace, when one is running: the name and the game's frame number.
	fn trace_mark(
		&mut self,
		_name: &str,
		_game_frame: u64,
	) {
	}

	/// Plays a loose audio file on a named group (loose music and radio files).
	fn play_stream(
		&mut self,
		file: &Path,
		group: &str,
		looped: bool,
	) -> SoundId;

	/// Sets the volume of a named group of loose files.
	fn set_group_volume(
		&mut self,
		group: &str,
		volume: f32,
	);
}

/// Clamps a master volume to the range the backends accept.
pub fn clamp_master_volume(volume: f32) -> f32 {
	volume.clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_report_with_nothing_loaded_names_every_file_and_loads_none() {
		let paths = [PathBuf::from("a.bank"), PathBuf::from("b.bank")];
		let report = BankReport::nothing_loaded(&paths, "no banks here");
		assert_eq!(report.banks.len(), 2);
		assert_eq!(report.loaded_count(), 0);
		assert_eq!(report.banks[1].path, paths[1]);
	}

	#[test]
	fn master_volume_is_kept_between_silent_and_full() {
		assert_eq!(clamp_master_volume(2.0), 1.0);
		assert_eq!(clamp_master_volume(-1.0), 0.0);
		assert_eq!(clamp_master_volume(0.25), 0.25);
	}
}
