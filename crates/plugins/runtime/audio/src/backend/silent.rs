//! The backend that makes no sound: it accepts every call, keeps what it was told, and ends sounds on time.
//!
//! It is the default for unit tests, the dedicated server, the oracle runner and every tool (docs/design/audio.md,
//! section 4). It opens nothing: no library, no file, no device.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use pz_core::LocalPlayerId;

use crate::logic::catalogue::EventCatalogue;
use crate::logic::ids::{SoundId, SoundIds};
use crate::logic::pose::Pose;
use crate::logic::sound_backend::{
	BackendInfo, BackendKind, BankReport, FrameInfo, Placement, SoundBackend, StopMode,
	clamp_master_volume,
};

/// How long a one-shot sound lasts when the catalogue has no length for its event. A stand-in chosen here, not a
/// measured value: it only decides when a silent run reports a sound as over.
pub const DEFAULT_ONE_SHOT_MS: u32 = 1000;

const SILENT_BANKS_REASON: &str = "the silent backend does not read banks";

/// One sound that is "playing" in silence.
#[derive(Debug, Clone)]
struct Voice {
	event: String,
	placement: Placement,
	parameters: BTreeMap<String, f32>,
	volume: f32,
	pitch: f32,
	timeline_ms: u32,
	key_offs: u32,
	/// Time left before a one-shot ends; none for a sound that runs until stopped.
	remaining_ms: Option<u32>,
}

/// Makes no sound and opens no audio device.
#[derive(Debug)]
pub struct Silent {
	catalogue: Arc<EventCatalogue>,
	ids: SoundIds,
	voices: HashMap<SoundId, Voice>,
	listeners: Vec<Option<Pose>>,
	globals: HashMap<String, f32>,
	vca_volumes: HashMap<String, f32>,
	bus_volumes: HashMap<String, f32>,
	group_volumes: HashMap<String, f32>,
	master_volume: f32,
	paused: bool,
	shut_down: bool,
}

impl Default for Silent {
	fn default() -> Silent {
		Silent::with_catalogue(Arc::new(EventCatalogue::new()))
	}
}

impl Silent {
	/// A silent backend that knows these events, so it can tell one-shots from loops and how long they last.
	pub fn with_catalogue(catalogue: Arc<EventCatalogue>) -> Silent {
		Silent {
			catalogue,
			ids: SoundIds::default(),
			voices: HashMap::new(),
			listeners: Vec::new(),
			globals: HashMap::new(),
			vca_volumes: HashMap::new(),
			bus_volumes: HashMap::new(),
			group_volumes: HashMap::new(),
			master_volume: 1.0,
			paused: false,
			shut_down: false,
		}
	}

	/// The master volume last set (1 until someone sets it).
	pub fn master_volume(&self) -> f32 {
		self.master_volume
	}

	/// Where the listener of a player was last placed.
	pub fn listener(
		&self,
		player: LocalPlayerId,
	) -> Option<Pose> {
		self.listeners.get(player.index()).copied().flatten()
	}

	/// How many listeners are kept.
	pub fn listener_count(&self) -> usize {
		self.listeners.len()
	}

	/// The value last set for a shared parameter.
	pub fn global(
		&self,
		name: &str,
	) -> Option<f32> {
		self.globals.get(name).copied()
	}

	/// The volume last set for a user-volume handle.
	pub fn vca_volume(
		&self,
		path: &str,
	) -> Option<f32> {
		self.vca_volumes.get(path).copied()
	}

	/// The volume last set for a bus.
	pub fn bus_volume(
		&self,
		path: &str,
	) -> Option<f32> {
		self.bus_volumes.get(path).copied()
	}

	/// The volume last set for a group of loose files.
	pub fn group_volume(
		&self,
		group: &str,
	) -> Option<f32> {
		self.group_volumes.get(group).copied()
	}

	/// Whether everything is paused.
	pub fn is_paused(&self) -> bool {
		self.paused
	}

	/// The value last set for a parameter of a playing sound.
	pub fn sound_parameter(
		&self,
		id: SoundId,
		name: &str,
	) -> Option<f32> {
		self.voices.get(&id)?.parameters.get(name).copied()
	}

	/// Where a playing sound is; none for a sound on the screen.
	pub fn sound_pose(
		&self,
		id: SoundId,
	) -> Option<Pose> {
		match self.voices.get(&id)?.placement {
			Placement::World(pose) => Some(pose),
			Placement::Screen => None,
		}
	}

	/// The volume of a playing sound.
	pub fn sound_volume(
		&self,
		id: SoundId,
	) -> Option<f32> {
		Some(self.voices.get(&id)?.volume)
	}

	/// The pitch of a playing sound.
	pub fn sound_pitch(
		&self,
		id: SoundId,
	) -> Option<f32> {
		Some(self.voices.get(&id)?.pitch)
	}

	/// The timeline position last set for a playing sound, in milliseconds.
	pub fn sound_timeline(
		&self,
		id: SoundId,
	) -> Option<u32> {
		Some(self.voices.get(&id)?.timeline_ms)
	}

	/// How many times a playing sound was told to go on from its sustain point.
	pub fn sound_key_offs(
		&self,
		id: SoundId,
	) -> Option<u32> {
		Some(self.voices.get(&id)?.key_offs)
	}

	/// The event a playing sound was started from.
	pub fn sound_event(
		&self,
		id: SoundId,
	) -> Option<&str> {
		Some(self.voices.get(&id)?.event.as_str())
	}

	/// How many sounds are playing.
	pub fn playing_count(&self) -> usize {
		self.voices.len()
	}

	fn start_voice(
		&mut self,
		event: &str,
		placement: Placement,
		looped: Option<bool>,
	) -> SoundId {
		if self.shut_down {
			return SoundId::NONE;
		}
		let id = self.ids.next_id();
		let remaining_ms = self.running_time(event, looped);
		let voice = Voice {
			event: event.to_owned(),
			placement,
			parameters: BTreeMap::new(),
			volume: 1.0,
			pitch: 1.0,
			timeline_ms: 0,
			key_offs: 0,
			remaining_ms,
		};
		self.voices.insert(id, voice);
		id
	}

	/// How long a sound runs: none for a loop. A loose file says whether it loops; an event says so itself.
	fn running_time(
		&self,
		event: &str,
		looped: Option<bool>,
	) -> Option<u32> {
		let Some(looped) = looped else {
			return self.event_running_time(event);
		};
		(!looped).then_some(DEFAULT_ONE_SHOT_MS)
	}

	fn event_running_time(
		&self,
		event: &str,
	) -> Option<u32> {
		let Some(info) = self.catalogue.event(event) else {
			return Some(DEFAULT_ONE_SHOT_MS);
		};
		if !info.is_one_shot {
			return None;
		}
		Some(u32::try_from(info.length_ms).ok().filter(|ms| *ms > 0).unwrap_or(DEFAULT_ONE_SHOT_MS))
	}

	fn voice_mut(
		&mut self,
		id: SoundId,
	) -> Option<&mut Voice> {
		if self.shut_down {
			return None;
		}
		self.voices.get_mut(&id)
	}
}

impl SoundBackend for Silent {
	fn info(&self) -> BackendInfo {
		BackendInfo {
			kind: BackendKind::Silent,
			fmod: None,
		}
	}

	fn load_banks(
		&mut self,
		paths: &[PathBuf],
	) -> BankReport {
		BankReport::nothing_loaded(paths, SILENT_BANKS_REASON)
	}

	fn catalogue(&self) -> Arc<EventCatalogue> {
		Arc::clone(&self.catalogue)
	}

	fn update(
		&mut self,
		frame: FrameInfo,
	) {
		if self.shut_down || self.paused {
			return;
		}
		for voice in self.voices.values_mut() {
			voice.remaining_ms =
				voice.remaining_ms.map(|left| left.saturating_sub(frame.elapsed_ms));
		}
		self.voices.retain(|_, voice| voice.remaining_ms != Some(0));
	}

	fn shutdown(&mut self) {
		self.voices.clear();
		self.shut_down = true;
	}

	fn set_listener_count(
		&mut self,
		count: u8,
	) {
		self.listeners.resize(usize::from(count), None);
	}

	fn set_listener(
		&mut self,
		player: LocalPlayerId,
		pose: Pose,
	) {
		if self.shut_down {
			return;
		}
		if self.listeners.len() <= player.index() {
			self.listeners.resize(player.index() + 1, None);
		}
		self.listeners[player.index()] = Some(pose);
	}

	fn play(
		&mut self,
		event: &str,
		placement: Placement,
		parameters: &[(&str, f32)],
	) -> SoundId {
		let id = self.start_voice(event, placement, None);
		for (name, value) in parameters {
			self.set_parameter(id, name, *value);
		}
		id
	}

	fn stop(
		&mut self,
		id: SoundId,
		_mode: StopMode,
	) {
		if !self.shut_down {
			self.voices.remove(&id);
		}
	}

	fn set_pose(
		&mut self,
		id: SoundId,
		pose: Pose,
	) {
		if let Some(voice) = self.voice_mut(id) {
			voice.placement = Placement::World(pose);
		}
	}

	fn set_parameter(
		&mut self,
		id: SoundId,
		name: &str,
		value: f32,
	) {
		if let Some(voice) = self.voice_mut(id) {
			voice.parameters.insert(name.to_owned(), value);
		}
	}

	fn set_volume(
		&mut self,
		id: SoundId,
		volume: f32,
	) {
		if let Some(voice) = self.voice_mut(id) {
			voice.volume = volume.max(0.0);
		}
	}

	fn set_pitch(
		&mut self,
		id: SoundId,
		pitch: f32,
	) {
		if let Some(voice) = self.voice_mut(id) {
			voice.pitch = pitch;
		}
	}

	fn set_timeline(
		&mut self,
		id: SoundId,
		milliseconds: u32,
	) {
		if let Some(voice) = self.voice_mut(id) {
			voice.timeline_ms = milliseconds;
		}
	}

	fn key_off(
		&mut self,
		id: SoundId,
	) {
		if let Some(voice) = self.voice_mut(id) {
			voice.key_offs += 1;
		}
	}

	fn is_playing(
		&self,
		id: SoundId,
	) -> bool {
		!self.shut_down && self.voices.contains_key(&id)
	}

	fn set_global(
		&mut self,
		name: &str,
		value: f32,
	) {
		if !self.shut_down {
			self.globals.insert(name.to_owned(), value);
		}
	}

	fn set_vca(
		&mut self,
		path: &str,
		volume: f32,
	) {
		if !self.shut_down {
			self.vca_volumes.insert(path.to_owned(), volume);
		}
	}

	fn set_bus_volume(
		&mut self,
		path: &str,
		volume: f32,
	) {
		if !self.shut_down {
			self.bus_volumes.insert(path.to_owned(), volume);
		}
	}

	fn set_master_volume(
		&mut self,
		volume: f32,
	) {
		if !self.shut_down {
			self.master_volume = clamp_master_volume(volume);
		}
	}

	fn pause(
		&mut self,
		paused: bool,
	) {
		if !self.shut_down {
			self.paused = paused;
		}
	}

	fn play_stream(
		&mut self,
		file: &Path,
		_group: &str,
		looped: bool,
	) -> SoundId {
		let name = file.to_string_lossy();
		self.start_voice(&name, Placement::Screen, Some(looped))
	}

	fn set_group_volume(
		&mut self,
		group: &str,
		volume: f32,
	) {
		if !self.shut_down {
			self.group_volumes.insert(group.to_owned(), volume);
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::logic::catalogue::EventInfo;

	fn silent_with_events() -> Silent {
		let catalogue = EventCatalogue::from_events([
			EventInfo::one_shot("event:/UI/Click", 300),
			EventInfo::looping("event:/World/Ambiance"),
		]);
		Silent::with_catalogue(Arc::new(catalogue))
	}

	fn frame(elapsed_ms: u32) -> FrameInfo {
		FrameInfo {
			elapsed_ms,
		}
	}

	#[test]
	fn the_silent_backend_remembers_volume_and_one_listener_per_player() {
		let mut audio = Silent::default();
		assert_eq!(audio.master_volume(), 1.0);
		audio.set_master_volume(2.0);
		assert_eq!(audio.master_volume(), 1.0);
		audio.set_listener(LocalPlayerId(1), Pose::at(3.0, 4.0, 0.0));
		assert_eq!(audio.listener(LocalPlayerId(1)), Some(Pose::at(3.0, 4.0, 0.0)));
		assert_eq!(audio.listener(LocalPlayerId::FIRST), None);
	}

	#[test]
	fn a_one_shot_ends_after_its_length_and_a_loop_runs_until_stopped() {
		let mut audio = silent_with_events();
		let click = audio.play("event:/UI/Click", Placement::Screen, &[]);
		let ambience = audio.play("event:/World/Ambiance", Placement::Screen, &[]);
		audio.update(frame(299));
		assert!(audio.is_playing(click));
		audio.update(frame(1));
		assert!(!audio.is_playing(click));
		audio.update(frame(600_000));
		assert!(audio.is_playing(ambience));
		audio.stop(ambience, StopMode::Fade);
		assert!(!audio.is_playing(ambience));
	}

	#[test]
	fn an_event_the_banks_do_not_hold_still_gets_an_id_and_ends_after_the_default_time() {
		let mut audio = silent_with_events();
		let id = audio.play("event:/Nothing/Here", Placement::Screen, &[]);
		assert!(!id.is_none());
		assert!(audio.is_playing(id));
		audio.update(frame(DEFAULT_ONE_SHOT_MS));
		assert!(!audio.is_playing(id));
	}

	#[test]
	fn an_ended_sound_is_not_confused_with_a_later_one() {
		let mut audio = silent_with_events();
		let first = audio.play("event:/UI/Click", Placement::Screen, &[]);
		audio.update(frame(300));
		let second = audio.play("event:/UI/Click", Placement::Screen, &[]);
		assert_ne!(first, second);
		audio.set_volume(first, 0.5);
		assert_eq!(audio.sound_volume(second), Some(1.0));
	}

	#[test]
	fn what_a_sound_is_told_is_kept_while_it_plays() {
		let mut audio = silent_with_events();
		let id = audio.play("event:/UI/Click", Placement::Screen, &[("Occlusion", 0.5)]);
		audio.set_parameter(id, "Distance", 7.0);
		audio.set_pose(id, Pose::at(1.0, 2.0, 0.0));
		audio.set_pitch(id, 1.5);
		audio.set_timeline(id, 40);
		audio.key_off(id);
		assert_eq!(audio.sound_parameter(id, "Occlusion"), Some(0.5));
		assert_eq!(audio.sound_parameter(id, "Distance"), Some(7.0));
		assert_eq!(audio.sound_pose(id), Some(Pose::at(1.0, 2.0, 0.0)));
		assert_eq!(audio.sound_pitch(id), Some(1.5));
		assert_eq!(audio.sound_timeline(id), Some(40));
		assert_eq!(audio.sound_key_offs(id), Some(1));
	}

	#[test]
	fn pausing_holds_time_still() {
		let mut audio = silent_with_events();
		let id = audio.play("event:/UI/Click", Placement::Screen, &[]);
		audio.pause(true);
		audio.update(frame(10_000));
		assert!(audio.is_playing(id));
		audio.pause(false);
		audio.update(frame(300));
		assert!(!audio.is_playing(id));
	}

	#[test]
	fn a_loose_file_loops_when_asked_to_and_ends_otherwise() {
		let mut audio = Silent::default();
		let looped = audio.play_stream(Path::new("music/theme.ogg"), "music", true);
		let once = audio.play_stream(Path::new("music/sting.ogg"), "music", false);
		audio.update(frame(DEFAULT_ONE_SHOT_MS));
		assert!(audio.is_playing(looped));
		assert!(!audio.is_playing(once));
	}

	#[test]
	fn nothing_works_after_shutdown() {
		let mut audio = silent_with_events();
		let id = audio.play("event:/World/Ambiance", Placement::Screen, &[]);
		audio.shutdown();
		assert!(!audio.is_playing(id));
		assert!(audio.play("event:/UI/Click", Placement::Screen, &[]).is_none());
		audio.set_global("Season", 2.0);
		assert_eq!(audio.global("Season"), None);
	}

	#[test]
	fn listener_count_trims_and_pads_the_listeners() {
		let mut audio = Silent::default();
		audio.set_listener_count(2);
		assert_eq!(audio.listener_count(), 2);
		audio.set_listener(LocalPlayerId(1), Pose::at(1.0, 1.0, 0.0));
		audio.set_listener_count(1);
		assert_eq!(audio.listener(LocalPlayerId(1)), None);
	}

	#[test]
	fn mix_and_global_settings_are_remembered() {
		let mut audio = Silent::default();
		audio.set_global("RainIntensity", 0.75);
		audio.set_vca("vca:/Settings_Music", 0.25);
		audio.set_bus_volume("bus:/InGame", 0.5);
		audio.set_group_volume("radio", 0.1);
		assert_eq!(audio.global("RainIntensity"), Some(0.75));
		assert_eq!(audio.vca_volume("vca:/Settings_Music"), Some(0.25));
		assert_eq!(audio.bus_volume("bus:/InGame"), Some(0.5));
		assert_eq!(audio.group_volume("radio"), Some(0.1));
	}
}
