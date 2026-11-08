//! A recording backend whose log the test can read after the backend went into the app: the backend and the test share it.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use pz_audio::{
	BackendInfo, BankReport, EventCatalogue, FrameInfo, LocalPlayerId, Placement, Pose,
	RecordedCall, Recording, SoundBackend, SoundId, StopMode,
};

/// The shared recording.
#[derive(Clone, Default)]
pub struct WatchedRecording {
	inner: Arc<Mutex<Recording>>,
}

impl WatchedRecording {
	/// A fresh recording.
	pub fn new() -> WatchedRecording {
		WatchedRecording::default()
	}

	/// The calls so far, oldest first.
	pub fn calls(&self) -> Vec<RecordedCall> {
		self.inner.lock().unwrap().calls().to_vec()
	}

	fn with<T>(
		&self,
		call: impl FnOnce(&mut Recording) -> T,
	) -> T {
		call(&mut self.inner.lock().unwrap())
	}
}

impl SoundBackend for WatchedRecording {
	fn info(&self) -> BackendInfo {
		self.with(|r| r.info())
	}

	fn load_banks(
		&mut self,
		paths: &[PathBuf],
	) -> BankReport {
		self.with(|r| r.load_banks(paths))
	}

	fn catalogue(&self) -> Arc<EventCatalogue> {
		self.with(|r| r.catalogue())
	}

	fn update(
		&mut self,
		frame: FrameInfo,
	) {
		self.with(|r| r.update(frame));
	}

	fn shutdown(&mut self) {
		self.with(|r| r.shutdown());
	}

	fn set_listener_count(
		&mut self,
		count: u8,
	) {
		self.with(|r| r.set_listener_count(count));
	}

	fn set_listener(
		&mut self,
		player: LocalPlayerId,
		pose: Pose,
	) {
		self.with(|r| r.set_listener(player, pose));
	}

	fn play(
		&mut self,
		event: &str,
		placement: Placement,
		parameters: &[(&str, f32)],
	) -> SoundId {
		self.with(|r| r.play(event, placement, parameters))
	}

	fn stop(
		&mut self,
		id: SoundId,
		mode: StopMode,
	) {
		self.with(|r| r.stop(id, mode));
	}

	fn set_pose(
		&mut self,
		id: SoundId,
		pose: Pose,
	) {
		self.with(|r| r.set_pose(id, pose));
	}

	fn set_parameter(
		&mut self,
		id: SoundId,
		name: &str,
		value: f32,
	) {
		self.with(|r| r.set_parameter(id, name, value));
	}

	fn set_volume(
		&mut self,
		id: SoundId,
		volume: f32,
	) {
		self.with(|r| r.set_volume(id, volume));
	}

	fn set_pitch(
		&mut self,
		id: SoundId,
		pitch: f32,
	) {
		self.with(|r| r.set_pitch(id, pitch));
	}

	fn set_timeline(
		&mut self,
		id: SoundId,
		milliseconds: u32,
	) {
		self.with(|r| r.set_timeline(id, milliseconds));
	}

	fn key_off(
		&mut self,
		id: SoundId,
	) {
		self.with(|r| r.key_off(id));
	}

	fn is_playing(
		&self,
		id: SoundId,
	) -> bool {
		self.with(|r| r.is_playing(id))
	}

	fn set_global(
		&mut self,
		name: &str,
		value: f32,
	) {
		self.with(|r| r.set_global(name, value));
	}

	fn set_vca(
		&mut self,
		path: &str,
		volume: f32,
	) {
		self.with(|r| r.set_vca(path, volume));
	}

	fn set_bus_volume(
		&mut self,
		path: &str,
		volume: f32,
	) {
		self.with(|r| r.set_bus_volume(path, volume));
	}

	fn set_master_volume(
		&mut self,
		volume: f32,
	) {
		self.with(|r| r.set_master_volume(volume));
	}

	fn pause(
		&mut self,
		paused: bool,
	) {
		self.with(|r| r.pause(paused));
	}

	fn play_stream(
		&mut self,
		file: &Path,
		group: &str,
		looped: bool,
	) -> SoundId {
		self.with(|r| r.play_stream(file, group, looped))
	}

	fn set_group_volume(
		&mut self,
		group: &str,
		volume: f32,
	) {
		self.with(|r| r.set_group_volume(group, volume));
	}
}
