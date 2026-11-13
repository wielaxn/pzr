//! One sound backend for two callers: the audio plugin's systems step it every tick, and the Lua sound classes play on it at once.
//!
//! The Lua sound calls hand a sound id back to the script, so they cannot go through the audio plugin's mailbox (a posted request
//! has no answer until the Audio stage). They call the backend itself. The backend is a trait object that can be sent but not
//! shared, so this wrapper puts it behind an `Arc<Mutex<..>>` and passes every call through: one clone becomes the audio plugin's
//! `AudioDevice` backend, another is lent to the Lua sound host. Sounds that Rust code starts still go through the mailbox.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use pz_audio::{
	AudioDevice, AudioReport, EventCatalogue, EventInfo, LocalPlayerId, MusicMarker, Pose, SoundId,
};
use pz_audio::{BackendInfo, BankReport, FrameInfo, Placement, SoundBackend, StopMode};

/// A backend that any number of holders can call.
#[derive(Clone)]
pub struct SharedSoundBackend {
	inner: Arc<Mutex<Box<dyn SoundBackend>>>,
}

impl SharedSoundBackend {
	/// Shares `backend`.
	pub fn new(backend: Box<dyn SoundBackend>) -> SharedSoundBackend {
		SharedSoundBackend {
			inner: Arc::new(Mutex::new(backend)),
		}
	}

	/// The audio plugin's device over this backend, for a host that inserts it before the plugin is added.
	pub fn audio_device(
		&self,
		report: AudioReport,
	) -> AudioDevice {
		AudioDevice::from_backend(Box::new(self.clone()), report)
	}

	fn lock(&self) -> MutexGuard<'_, Box<dyn SoundBackend>> {
		self.inner.lock().unwrap_or_else(PoisonError::into_inner)
	}
}

impl SoundBackend for SharedSoundBackend {
	fn info(&self) -> BackendInfo {
		self.lock().info()
	}

	fn load_banks(
		&mut self,
		paths: &[PathBuf],
	) -> BankReport {
		self.lock().load_banks(paths)
	}

	fn catalogue(&self) -> Arc<EventCatalogue> {
		self.lock().catalogue()
	}

	fn event_info(
		&self,
		path: &str,
	) -> Option<EventInfo> {
		self.lock().event_info(path)
	}

	fn event_exists(
		&self,
		path: &str,
	) -> bool {
		self.lock().event_exists(path)
	}

	fn update(
		&mut self,
		frame: FrameInfo,
	) {
		self.lock().update(frame);
	}

	fn shutdown(&mut self) {
		self.lock().shutdown();
	}

	fn set_listener_count(
		&mut self,
		count: u8,
	) {
		self.lock().set_listener_count(count);
	}

	fn set_listener(
		&mut self,
		player: LocalPlayerId,
		pose: Pose,
	) {
		self.lock().set_listener(player, pose);
	}

	fn play(
		&mut self,
		event: &str,
		placement: Placement,
		parameters: &[(&str, f32)],
	) -> SoundId {
		self.lock().play(event, placement, parameters)
	}

	fn stop(
		&mut self,
		id: SoundId,
		mode: StopMode,
	) {
		self.lock().stop(id, mode);
	}

	fn set_pose(
		&mut self,
		id: SoundId,
		pose: Pose,
	) {
		self.lock().set_pose(id, pose);
	}

	fn set_parameter(
		&mut self,
		id: SoundId,
		name: &str,
		value: f32,
	) {
		self.lock().set_parameter(id, name, value);
	}

	fn set_volume(
		&mut self,
		id: SoundId,
		volume: f32,
	) {
		self.lock().set_volume(id, volume);
	}

	fn set_pitch(
		&mut self,
		id: SoundId,
		pitch: f32,
	) {
		self.lock().set_pitch(id, pitch);
	}

	fn set_timeline(
		&mut self,
		id: SoundId,
		milliseconds: u32,
	) {
		self.lock().set_timeline(id, milliseconds);
	}

	fn key_off(
		&mut self,
		id: SoundId,
	) {
		self.lock().key_off(id);
	}

	fn is_playing(
		&self,
		id: SoundId,
	) -> bool {
		self.lock().is_playing(id)
	}

	fn set_global(
		&mut self,
		name: &str,
		value: f32,
	) {
		self.lock().set_global(name, value);
	}

	fn set_vca(
		&mut self,
		path: &str,
		volume: f32,
	) {
		self.lock().set_vca(path, volume);
	}

	fn set_bus_volume(
		&mut self,
		path: &str,
		volume: f32,
	) {
		self.lock().set_bus_volume(path, volume);
	}

	fn set_master_volume(
		&mut self,
		volume: f32,
	) {
		self.lock().set_master_volume(volume);
	}

	fn pause(
		&mut self,
		paused: bool,
	) {
		self.lock().pause(paused);
	}

	fn prepare_mix(&mut self) {
		self.lock().prepare_mix();
	}

	fn start_music(&mut self) {
		self.lock().start_music();
	}

	fn take_music_markers(&mut self) -> Vec<MusicMarker> {
		self.lock().take_music_markers()
	}

	fn pause_game_sound(
		&mut self,
		paused: bool,
	) {
		self.lock().pause_game_sound(paused);
	}

	fn trace_mark(
		&mut self,
		name: &str,
		game_frame: u64,
	) {
		self.lock().trace_mark(name, game_frame);
	}

	fn play_stream(
		&mut self,
		file: &Path,
		group: &str,
		looped: bool,
	) -> SoundId {
		self.lock().play_stream(file, group, looped)
	}

	fn set_group_volume(
		&mut self,
		group: &str,
		volume: f32,
	) {
		self.lock().set_group_volume(group, volume);
	}
}
