//! What the client thread asks of the audio thread, and the state the two threads share.

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use crate::logic::catalogue::EventCatalogue;
use crate::logic::ids::SoundId;
use crate::logic::music::MusicMarker;
use crate::logic::pose::Pose;
use crate::logic::sound_backend::{BankReport, Placement, StopMode};

/// One request to the audio thread. Handles never travel: sounds are named by [`SoundId`] and the audio thread keeps the
/// handle that goes with it.
pub(super) enum Command {
	/// Start an event.
	Play {
		id: SoundId,
		event: String,
		placement: Placement,
		parameters: Vec<(String, f32)>,
	},
	/// Start a loose file.
	PlayStream {
		id: SoundId,
		file: PathBuf,
		group: String,
		looped: bool,
	},
	/// Stop a sound.
	Stop {
		id: SoundId,
		mode: StopMode,
	},
	/// Move a sound.
	SetPose {
		id: SoundId,
		pose: Pose,
	},
	/// Set a parameter of a sound.
	SetParameter {
		id: SoundId,
		name: String,
		value: f32,
	},
	/// Set the volume of a sound.
	SetVolume {
		id: SoundId,
		volume: f32,
	},
	/// Set the pitch of a sound.
	SetPitch {
		id: SoundId,
		pitch: f32,
	},
	/// Jump a sound to a time in its timeline.
	SetTimeline {
		id: SoundId,
		milliseconds: u32,
	},
	/// Let a sound go on from its sustain point.
	KeyOff {
		id: SoundId,
	},
	/// Set how many listeners there are.
	SetListenerCount {
		count: u8,
	},
	/// Place a listener.
	SetListener {
		index: u8,
		pose: Pose,
	},
	/// Set a parameter shared by all events.
	SetGlobal {
		name: String,
		value: f32,
	},
	/// Set a user-volume handle.
	SetVca {
		path: String,
		volume: f32,
	},
	/// Set the volume of a bus.
	SetBusVolume {
		path: String,
		volume: f32,
	},
	/// Set the master volume.
	SetMasterVolume {
		volume: f32,
	},
	/// Pause or resume everything.
	Pause {
		paused: bool,
	},
	/// Set the volume of a group of loose files.
	SetGroupVolume {
		group: String,
		volume: f32,
	},
	/// Make the channel group the game's sounds are paused with.
	PrepareMix,
	/// Start the one music instance.
	StartMusic,
	/// Pause or resume the game's own sound (the in-game bus and its channel group).
	PauseGame {
		paused: bool,
	},
	/// Write a scenario step into the call trace, with the host's own clock and game frame.
	Mark {
		name: String,
		unix_ms: u64,
		game_frame: u64,
	},
	/// Run the Studio update and notice sounds that ended.
	Update,
	/// Load banks and answer with what they hold.
	LoadBanks {
		paths: Vec<PathBuf>,
		reply: Sender<BankReport>,
	},
	/// Stop everything, let go of the libraries and end the thread.
	Shutdown,
}

impl Command {
	/// A request that may be dropped when the queue is full: the next one of its kind replaces it anyway.
	pub(super) fn is_droppable(&self) -> bool {
		matches!(self, Command::SetPose { .. } | Command::SetListener { .. })
	}
}

/// What the audio thread publishes and the client thread reads. Counters are for the harness validity checks.
#[derive(Default)]
pub(super) struct Shared {
	/// The events of the loaded banks.
	pub catalogue: Mutex<Arc<EventCatalogue>>,
	/// Sounds started and not yet over.
	pub playing: Mutex<HashSet<SoundId>>,
	/// The timeline markers the music event passed and the client has not taken yet.
	pub markers: Mutex<Vec<MusicMarker>>,
	/// Requests thrown away because the queue stayed full.
	pub dropped_commands: AtomicU64,
	/// Requests FMOD refused (other than an unknown event).
	pub command_errors: AtomicU64,
	/// Requests to play an event no bank holds.
	pub unknown_events: AtomicU64,
	/// Updates the audio thread ran.
	pub updates: AtomicU64,
	/// Set when the audio thread ended without being asked to.
	pub failed: AtomicBool,
	/// The last refusal, for the log.
	pub last_error: Mutex<Option<String>>,
}

impl Shared {
	/// Counts a request FMOD refused and keeps its message.
	pub fn note_error(
		&self,
		message: String,
	) {
		self.command_errors.fetch_add(1, Ordering::Relaxed);
		*locked(&self.last_error) = Some(message);
	}

	/// Marks a sound as over.
	pub fn sound_ended(
		&self,
		id: SoundId,
	) {
		locked(&self.playing).remove(&id);
	}
}

/// Locks a mutex; a panic in the audio thread must not stop the client thread, so a poisoned lock is used as it is.
pub(super) fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
	mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
