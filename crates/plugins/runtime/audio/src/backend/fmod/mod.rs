//! The `Fmod` backend: the user's installed FMOD libraries, loaded at run time (docs/design/audio.md, section 5).
//!
//! One audio thread owns the FMOD system and every handle. The client thread sends it requests through a bounded queue and
//! reads back only what the thread publishes (the event catalogue and which sounds still play). A failure or a panic in the
//! audio thread turns the backend silent; it never stops the simulation.
//!
//! - [`sys`]: the only module with `unsafe`: our declarations of the 159 functions, the lookup by name, safe wrappers.
//! - [`engine`]: what the audio thread does with a request.
//! - [`commands`]: the requests and the state the two threads share.

mod commands;
mod engine;
#[cfg(test)]
#[allow(unsafe_code)] // fake C functions stand in for the library
mod fake;
#[allow(unsafe_code)]
pub mod sys;
#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::sync::mpsc::{self, SyncSender, TrySendError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use pz_core::LocalPlayerId;

use crate::logic::catalogue::EventCatalogue;
use crate::logic::ids::{SoundId, SoundIds};
use crate::logic::music::MusicMarker;
use crate::logic::pose::Pose;
use crate::logic::sound_backend::{
	BackendInfo, BackendKind, BankReport, FmodInfo, FmodOutput, FrameInfo, Placement, SoundBackend,
	StopMode, clamp_master_volume,
};
use commands::{Command, Shared, locked};
use engine::{Engine, Flow};
use sys::trace::Tracer;
use sys::{FunctionTable, OpenError};

/// How many requests the queue holds before the client thread has to wait or drop one.
const QUEUE_CAPACITY: usize = 4096;

/// How long a request that must not be lost waits for room in a full queue before it is dropped and counted. Keeps a stuck
/// audio thread from stalling the client for more than this.
const FULL_QUEUE_PATIENCE: Duration = Duration::from_millis(50);

/// Pause between tries while the queue is full.
const FULL_QUEUE_RETRY_PAUSE: Duration = Duration::from_millis(1);

/// How long loading the banks may take before the report says it did not finish. The pinned banks load in 240 to 325 ms
/// (spec/audio/banks-and-events.md B1); this leaves a wide margin for a slow disk.
const BANK_LOAD_PATIENCE: Duration = Duration::from_secs(120);

/// How long starting the audio thread may take.
const START_PATIENCE: Duration = Duration::from_secs(30);

/// What the Fmod backend needs to start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FmodSettings {
	/// The folder holding `libfmod.so` and `libfmodstudio.so` (default `<install>/natives`; the install comes from the
	/// settings file, never from a constant).
	pub natives_dir: PathBuf,
	/// Where the mix goes.
	pub output: FmodOutput,
	/// A file the call trace (`pzr-audio-trace/1`) is written to; none for no trace (the default).
	pub trace_file: Option<PathBuf>,
}

/// Why the Fmod backend did not start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FmodStartError {
	/// What went wrong, in words for a log.
	pub message: String,
}

impl std::fmt::Display for FmodStartError {
	fn fmt(
		&self,
		formatter: &mut std::fmt::Formatter<'_>,
	) -> std::fmt::Result {
		formatter.write_str(&self.message)
	}
}

impl std::error::Error for FmodStartError {}

impl From<OpenError> for FmodStartError {
	fn from(error: OpenError) -> FmodStartError {
		FmodStartError {
			message: error.to_string(),
		}
	}
}

/// Counters for the harness validity checks (docs/design/audio.md, section 6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FmodStats {
	/// Requests thrown away because the queue stayed full. Must be 0 in a valid run.
	pub dropped_commands: u64,
	/// Requests FMOD refused, other than unknown events.
	pub command_errors: u64,
	/// Requests to play an event no bank holds (expected for names the data lists but the banks lack).
	pub unknown_events: u64,
	/// Updates the audio thread ran.
	pub updates: u64,
}

/// Plays through the user's installed FMOD.
pub struct FmodBackend {
	sender: SyncSender<Command>,
	shared: Arc<Shared>,
	ids: SoundIds,
	thread: Option<JoinHandle<()>>,
	info: FmodInfo,
}

impl FmodBackend {
	/// Loads the libraries from the folder and starts the audio thread. Core is opened before Studio.
	pub fn start(settings: &FmodSettings) -> Result<FmodBackend, FmodStartError> {
		let mut table =
			sys::load_libraries(&settings.natives_dir).map_err(|error| FmodStartError {
				message: error.message,
			})?;
		if let Some(path) = &settings.trace_file {
			let tracer = Tracer::to_file(path, FunctionTable::SYMBOLS.len()).map_err(|error| {
				FmodStartError {
					message: format!("cannot write the call trace {}: {error}", path.display()),
				}
			})?;
			table.attach_tracer(tracer);
		}
		FmodBackend::start_with_table(table, settings.output)
	}

	/// Starts the audio thread over a function table already resolved (a fake one in tests).
	pub(crate) fn start_with_table(
		table: FunctionTable,
		output: FmodOutput,
	) -> Result<FmodBackend, FmodStartError> {
		let shared = Arc::new(Shared::default());
		let (sender, receiver) = mpsc::sync_channel(QUEUE_CAPACITY);
		let (ready_sender, ready) = mpsc::channel();
		let thread_shared = Arc::clone(&shared);
		let thread = std::thread::Builder::new()
			.name("pz-audio".to_owned())
			.spawn(move || run_audio_thread(table, output, thread_shared, receiver, ready_sender))
			.map_err(|error| FmodStartError {
				message: format!("cannot start the audio thread: {error}"),
			})?;
		let started = ready.recv_timeout(START_PATIENCE).map_err(|_| FmodStartError {
			message: "the audio thread did not answer".to_owned(),
		})?;
		match started {
			Ok(info) => Ok(FmodBackend {
				sender,
				shared,
				ids: SoundIds::default(),
				thread: Some(thread),
				info,
			}),
			Err(error) => {
				let _ = thread.join();
				Err(error.into())
			}
		}
	}

	/// The counters for the validity checks.
	pub fn stats(&self) -> FmodStats {
		FmodStats {
			dropped_commands: self.shared.dropped_commands.load(Ordering::Relaxed),
			command_errors: self.shared.command_errors.load(Ordering::Relaxed),
			unknown_events: self.shared.unknown_events.load(Ordering::Relaxed),
			updates: self.shared.updates.load(Ordering::Relaxed),
		}
	}

	/// The last request FMOD refused, in words.
	pub fn last_error(&self) -> Option<String> {
		locked(&self.shared.last_error).clone()
	}

	/// Whether the audio thread ended without being asked to; the backend then ignores every call.
	pub fn has_failed(&self) -> bool {
		self.shared.failed.load(Ordering::Relaxed)
	}

	fn send(
		&self,
		command: Command,
	) -> bool {
		if self.has_failed() {
			return false;
		}
		if command.is_droppable() {
			return self.try_send_once(command);
		}
		self.send_with_patience(command)
	}

	fn try_send_once(
		&self,
		command: Command,
	) -> bool {
		match self.sender.try_send(command) {
			Ok(()) => true,
			Err(TrySendError::Full(_)) => self.count_dropped(),
			Err(TrySendError::Disconnected(_)) => self.mark_failed(),
		}
	}

	fn send_with_patience(
		&self,
		mut command: Command,
	) -> bool {
		let give_up_at = Instant::now() + FULL_QUEUE_PATIENCE;
		loop {
			match self.sender.try_send(command) {
				Ok(()) => return true,
				Err(TrySendError::Disconnected(_)) => return self.mark_failed(),
				Err(TrySendError::Full(returned)) => command = returned,
			}
			if Instant::now() >= give_up_at {
				return self.count_dropped();
			}
			std::thread::sleep(FULL_QUEUE_RETRY_PAUSE);
		}
	}

	fn count_dropped(&self) -> bool {
		self.shared.dropped_commands.fetch_add(1, Ordering::Relaxed);
		false
	}

	fn mark_failed(&self) -> bool {
		self.shared.failed.store(true, Ordering::Relaxed);
		false
	}

	fn begin_sound(&mut self) -> SoundId {
		let id = self.ids.next_id();
		locked(&self.shared.playing).insert(id);
		id
	}

	fn undo_begin(
		&self,
		id: SoundId,
		sent: bool,
	) -> SoundId {
		if sent {
			return id;
		}
		self.shared.sound_ended(id);
		if self.has_failed() {
			SoundId::NONE
		} else {
			id
		}
	}
}

/// The body of the audio thread. A panic ends it and marks the backend failed.
fn run_audio_thread(
	table: FunctionTable,
	output: FmodOutput,
	shared: Arc<Shared>,
	receiver: mpsc::Receiver<Command>,
	ready: mpsc::Sender<Result<FmodInfo, OpenError>>,
) {
	let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
		let mut engine = match Engine::start(table, output, Arc::clone(&shared)) {
			Ok(engine) => engine,
			Err(error) => {
				let _ = ready.send(Err(error));
				return;
			}
		};
		let _ = ready.send(Ok(engine.info(output)));
		while let Ok(command) = receiver.recv() {
			if engine.handle(command) == Flow::Stop {
				break;
			}
		}
		engine.shutdown();
	}));
	if outcome.is_err() {
		shared.failed.store(true, Ordering::Relaxed);
	}
}

impl SoundBackend for FmodBackend {
	fn info(&self) -> BackendInfo {
		BackendInfo {
			kind: BackendKind::Fmod,
			fmod: Some(self.info.clone()),
		}
	}

	fn load_banks(
		&mut self,
		paths: &[PathBuf],
	) -> BankReport {
		let (reply, answer) = mpsc::channel();
		let asked = self.send(Command::LoadBanks {
			paths: paths.to_vec(),
			reply,
		});
		if !asked {
			return BankReport::nothing_loaded(paths, "the audio thread could not be asked");
		}
		answer.recv_timeout(BANK_LOAD_PATIENCE).unwrap_or_else(|_| {
			BankReport::nothing_loaded(paths, "loading the banks did not finish")
		})
	}

	fn catalogue(&self) -> Arc<EventCatalogue> {
		Arc::clone(&locked(&self.shared.catalogue))
	}

	fn update(
		&mut self,
		_frame: FrameInfo,
	) {
		self.send(Command::Update);
	}

	fn shutdown(&mut self) {
		let Some(thread) = self.thread.take() else {
			return;
		};
		self.send(Command::Shutdown);
		let _ = thread.join();
		locked(&self.shared.playing).clear();
		self.shared.failed.store(true, Ordering::Relaxed);
	}

	fn set_listener_count(
		&mut self,
		count: u8,
	) {
		self.send(Command::SetListenerCount {
			count,
		});
	}

	fn set_listener(
		&mut self,
		player: LocalPlayerId,
		pose: Pose,
	) {
		self.send(Command::SetListener {
			index: player.0,
			pose,
		});
	}

	fn play(
		&mut self,
		event: &str,
		placement: Placement,
		parameters: &[(&str, f32)],
	) -> SoundId {
		if self.has_failed() {
			return SoundId::NONE;
		}
		let id = self.begin_sound();
		let parameters =
			parameters.iter().map(|(name, value)| ((*name).to_owned(), *value)).collect();
		let sent = self.send(Command::Play {
			id,
			event: event.to_owned(),
			placement,
			parameters,
		});
		self.undo_begin(id, sent)
	}

	fn stop(
		&mut self,
		id: SoundId,
		mode: StopMode,
	) {
		self.shared.sound_ended(id);
		self.send(Command::Stop {
			id,
			mode,
		});
	}

	fn set_pose(
		&mut self,
		id: SoundId,
		pose: Pose,
	) {
		self.send(Command::SetPose {
			id,
			pose,
		});
	}

	fn set_parameter(
		&mut self,
		id: SoundId,
		name: &str,
		value: f32,
	) {
		self.send(Command::SetParameter {
			id,
			name: name.to_owned(),
			value,
		});
	}

	fn set_volume(
		&mut self,
		id: SoundId,
		volume: f32,
	) {
		self.send(Command::SetVolume {
			id,
			volume: volume.max(0.0),
		});
	}

	fn set_pitch(
		&mut self,
		id: SoundId,
		pitch: f32,
	) {
		self.send(Command::SetPitch {
			id,
			pitch,
		});
	}

	fn set_timeline(
		&mut self,
		id: SoundId,
		milliseconds: u32,
	) {
		self.send(Command::SetTimeline {
			id,
			milliseconds,
		});
	}

	fn key_off(
		&mut self,
		id: SoundId,
	) {
		self.send(Command::KeyOff {
			id,
		});
	}

	fn is_playing(
		&self,
		id: SoundId,
	) -> bool {
		!self.has_failed() && locked(&self.shared.playing).contains(&id)
	}

	fn set_global(
		&mut self,
		name: &str,
		value: f32,
	) {
		self.send(Command::SetGlobal {
			name: name.to_owned(),
			value,
		});
	}

	fn set_vca(
		&mut self,
		path: &str,
		volume: f32,
	) {
		self.send(Command::SetVca {
			path: path.to_owned(),
			volume,
		});
	}

	fn set_bus_volume(
		&mut self,
		path: &str,
		volume: f32,
	) {
		self.send(Command::SetBusVolume {
			path: path.to_owned(),
			volume,
		});
	}

	fn set_master_volume(
		&mut self,
		volume: f32,
	) {
		self.send(Command::SetMasterVolume {
			volume: clamp_master_volume(volume),
		});
	}

	fn pause(
		&mut self,
		paused: bool,
	) {
		self.send(Command::Pause {
			paused,
		});
	}

	fn prepare_mix(&mut self) {
		self.send(Command::PrepareMix);
	}

	fn start_music(&mut self) {
		self.send(Command::StartMusic);
	}

	fn take_music_markers(&mut self) -> Vec<MusicMarker> {
		std::mem::take(&mut *locked(&self.shared.markers))
	}

	fn pause_game_sound(
		&mut self,
		paused: bool,
	) {
		self.send(Command::PauseGame {
			paused,
		});
	}

	fn trace_mark(
		&mut self,
		name: &str,
		game_frame: u64,
	) {
		let unix_ms = SystemTime::now()
			.duration_since(UNIX_EPOCH)
			.map_or(0, |since| since.as_millis() as u64);
		self.send(Command::Mark {
			name: name.to_owned(),
			unix_ms,
			game_frame,
		});
	}

	fn play_stream(
		&mut self,
		file: &Path,
		group: &str,
		looped: bool,
	) -> SoundId {
		if self.has_failed() {
			return SoundId::NONE;
		}
		let id = self.begin_sound();
		let sent = self.send(Command::PlayStream {
			id,
			file: file.to_path_buf(),
			group: group.to_owned(),
			looped,
		});
		self.undo_begin(id, sent)
	}

	fn set_group_volume(
		&mut self,
		group: &str,
		volume: f32,
	) {
		self.send(Command::SetGroupVolume {
			group: group.to_owned(),
			volume,
		});
	}
}

impl Drop for FmodBackend {
	fn drop(&mut self) {
		SoundBackend::shutdown(self);
	}
}
