//! The silent backend that also keeps an ordered log of every call it got, for tests and for the engine side of the
//! audio trace comparison (docs/design/audio.md, section 6).

use std::path::{Path, PathBuf};
use std::sync::Arc;

use pz_core::LocalPlayerId;

use crate::backend::silent::Silent;
use crate::logic::catalogue::EventCatalogue;
use crate::logic::ids::SoundId;
use crate::logic::pose::Pose;
use crate::logic::sound_backend::{
	BackendInfo, BackendKind, BankReport, FrameInfo, Placement, SoundBackend, StopMode,
};

/// One call made to a backend, with the arguments it carried.
#[derive(Debug, Clone, PartialEq)]
pub enum RecordedCall {
	/// `load_banks`, with the files asked for.
	LoadBanks {
		paths: Vec<PathBuf>,
	},
	/// `update`, with the time since the last frame.
	Update {
		elapsed_ms: u32,
	},
	/// `shutdown`.
	Shutdown,
	/// `set_listener_count`.
	SetListenerCount {
		count: u8,
	},
	/// `set_listener`.
	SetListener {
		player: LocalPlayerId,
		pose: Pose,
	},
	/// `play`, with the id the backend gave back.
	Play {
		id: SoundId,
		event: String,
		placement: Placement,
		parameters: Vec<(String, f32)>,
	},
	/// `stop`.
	Stop {
		id: SoundId,
		mode: StopMode,
	},
	/// `set_pose`.
	SetPose {
		id: SoundId,
		pose: Pose,
	},
	/// `set_parameter`.
	SetParameter {
		id: SoundId,
		name: String,
		value: f32,
	},
	/// `set_volume`.
	SetVolume {
		id: SoundId,
		volume: f32,
	},
	/// `set_pitch`.
	SetPitch {
		id: SoundId,
		pitch: f32,
	},
	/// `set_timeline`.
	SetTimeline {
		id: SoundId,
		milliseconds: u32,
	},
	/// `key_off`.
	KeyOff {
		id: SoundId,
	},
	/// `set_global`.
	SetGlobal {
		name: String,
		value: f32,
	},
	/// `set_vca`.
	SetVca {
		path: String,
		volume: f32,
	},
	/// `set_bus_volume`.
	SetBusVolume {
		path: String,
		volume: f32,
	},
	/// `set_master_volume`.
	SetMasterVolume {
		volume: f32,
	},
	/// `pause`.
	Pause {
		paused: bool,
	},
	/// `play_stream`, with the id the backend gave back.
	PlayStream {
		id: SoundId,
		file: PathBuf,
		group: String,
		looped: bool,
	},
	/// `set_group_volume`.
	SetGroupVolume {
		group: String,
		volume: f32,
	},
	/// `prepare_mix`.
	PrepareMix,
	/// `start_music`.
	StartMusic,
	/// `pause_game_sound`.
	PauseGameSound {
		paused: bool,
	},
	/// `trace_mark`.
	TraceMark {
		name: String,
		game_frame: u64,
	},
}

/// A [`Silent`] backend plus the log of the calls it got, in order.
#[derive(Debug, Default)]
pub struct Recording {
	silent: Silent,
	calls: Vec<RecordedCall>,
}

impl Recording {
	/// A recording backend that knows no events.
	pub fn new() -> Recording {
		Recording::default()
	}

	/// A recording backend that knows these events (see [`Silent::with_catalogue`]).
	pub fn with_catalogue(catalogue: Arc<EventCatalogue>) -> Recording {
		Recording {
			silent: Silent::with_catalogue(catalogue),
			calls: Vec::new(),
		}
	}

	/// The calls so far, oldest first.
	pub fn calls(&self) -> &[RecordedCall] {
		&self.calls
	}

	/// Hands over the calls so far and starts a new log.
	pub fn take_calls(&mut self) -> Vec<RecordedCall> {
		std::mem::take(&mut self.calls)
	}

	/// The silent backend underneath, to read what it was told.
	pub fn silent(&self) -> &Silent {
		&self.silent
	}
}

impl SoundBackend for Recording {
	fn info(&self) -> BackendInfo {
		BackendInfo {
			kind: BackendKind::Recording,
			fmod: None,
		}
	}

	fn load_banks(
		&mut self,
		paths: &[PathBuf],
	) -> BankReport {
		self.calls.push(RecordedCall::LoadBanks {
			paths: paths.to_vec(),
		});
		self.silent.load_banks(paths)
	}

	fn catalogue(&self) -> Arc<EventCatalogue> {
		self.silent.catalogue()
	}

	fn update(
		&mut self,
		frame: FrameInfo,
	) {
		self.calls.push(RecordedCall::Update {
			elapsed_ms: frame.elapsed_ms,
		});
		self.silent.update(frame);
	}

	fn shutdown(&mut self) {
		self.calls.push(RecordedCall::Shutdown);
		self.silent.shutdown();
	}

	fn set_listener_count(
		&mut self,
		count: u8,
	) {
		self.calls.push(RecordedCall::SetListenerCount {
			count,
		});
		self.silent.set_listener_count(count);
	}

	fn set_listener(
		&mut self,
		player: LocalPlayerId,
		pose: Pose,
	) {
		self.calls.push(RecordedCall::SetListener {
			player,
			pose,
		});
		self.silent.set_listener(player, pose);
	}

	fn play(
		&mut self,
		event: &str,
		placement: Placement,
		parameters: &[(&str, f32)],
	) -> SoundId {
		let id = self.silent.play(event, placement, parameters);
		self.calls.push(RecordedCall::Play {
			id,
			event: event.to_owned(),
			placement,
			parameters: parameters
				.iter()
				.map(|(name, value)| ((*name).to_owned(), *value))
				.collect(),
		});
		id
	}

	fn stop(
		&mut self,
		id: SoundId,
		mode: StopMode,
	) {
		self.calls.push(RecordedCall::Stop {
			id,
			mode,
		});
		self.silent.stop(id, mode);
	}

	fn set_pose(
		&mut self,
		id: SoundId,
		pose: Pose,
	) {
		self.calls.push(RecordedCall::SetPose {
			id,
			pose,
		});
		self.silent.set_pose(id, pose);
	}

	fn set_parameter(
		&mut self,
		id: SoundId,
		name: &str,
		value: f32,
	) {
		self.calls.push(RecordedCall::SetParameter {
			id,
			name: name.to_owned(),
			value,
		});
		self.silent.set_parameter(id, name, value);
	}

	fn set_volume(
		&mut self,
		id: SoundId,
		volume: f32,
	) {
		self.calls.push(RecordedCall::SetVolume {
			id,
			volume,
		});
		self.silent.set_volume(id, volume);
	}

	fn set_pitch(
		&mut self,
		id: SoundId,
		pitch: f32,
	) {
		self.calls.push(RecordedCall::SetPitch {
			id,
			pitch,
		});
		self.silent.set_pitch(id, pitch);
	}

	fn set_timeline(
		&mut self,
		id: SoundId,
		milliseconds: u32,
	) {
		self.calls.push(RecordedCall::SetTimeline {
			id,
			milliseconds,
		});
		self.silent.set_timeline(id, milliseconds);
	}

	fn key_off(
		&mut self,
		id: SoundId,
	) {
		self.calls.push(RecordedCall::KeyOff {
			id,
		});
		self.silent.key_off(id);
	}

	fn is_playing(
		&self,
		id: SoundId,
	) -> bool {
		self.silent.is_playing(id)
	}

	fn set_global(
		&mut self,
		name: &str,
		value: f32,
	) {
		self.calls.push(RecordedCall::SetGlobal {
			name: name.to_owned(),
			value,
		});
		self.silent.set_global(name, value);
	}

	fn set_vca(
		&mut self,
		path: &str,
		volume: f32,
	) {
		self.calls.push(RecordedCall::SetVca {
			path: path.to_owned(),
			volume,
		});
		self.silent.set_vca(path, volume);
	}

	fn set_bus_volume(
		&mut self,
		path: &str,
		volume: f32,
	) {
		self.calls.push(RecordedCall::SetBusVolume {
			path: path.to_owned(),
			volume,
		});
		self.silent.set_bus_volume(path, volume);
	}

	fn set_master_volume(
		&mut self,
		volume: f32,
	) {
		self.calls.push(RecordedCall::SetMasterVolume {
			volume,
		});
		self.silent.set_master_volume(volume);
	}

	fn pause(
		&mut self,
		paused: bool,
	) {
		self.calls.push(RecordedCall::Pause {
			paused,
		});
		self.silent.pause(paused);
	}

	fn prepare_mix(&mut self) {
		self.calls.push(RecordedCall::PrepareMix);
	}

	fn start_music(&mut self) {
		self.calls.push(RecordedCall::StartMusic);
	}

	fn pause_game_sound(
		&mut self,
		paused: bool,
	) {
		self.calls.push(RecordedCall::PauseGameSound {
			paused,
		});
	}

	fn trace_mark(
		&mut self,
		name: &str,
		game_frame: u64,
	) {
		self.calls.push(RecordedCall::TraceMark {
			name: name.to_owned(),
			game_frame,
		});
	}

	fn play_stream(
		&mut self,
		file: &Path,
		group: &str,
		looped: bool,
	) -> SoundId {
		let id = self.silent.play_stream(file, group, looped);
		self.calls.push(RecordedCall::PlayStream {
			id,
			file: file.to_path_buf(),
			group: group.to_owned(),
			looped,
		});
		id
	}

	fn set_group_volume(
		&mut self,
		group: &str,
		volume: f32,
	) {
		self.calls.push(RecordedCall::SetGroupVolume {
			group: group.to_owned(),
			volume,
		});
		self.silent.set_group_volume(group, volume);
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_log_keeps_every_call_in_order_with_the_ids_handed_out() {
		let mut audio = Recording::new();
		let click = audio.play("event:/UI/Click", Placement::Screen, &[("Occlusion", 0.0)]);
		audio.set_volume(click, 0.5);
		audio.set_global("Season", 2.0);
		audio.stop(click, StopMode::Immediate);
		let calls = audio.take_calls();
		assert_eq!(calls.len(), 4);
		assert_eq!(
			calls[0],
			RecordedCall::Play {
				id: click,
				event: "event:/UI/Click".to_owned(),
				placement: Placement::Screen,
				parameters: vec![("Occlusion".to_owned(), 0.0)],
			}
		);
		assert_eq!(
			calls[3],
			RecordedCall::Stop {
				id: click,
				mode: StopMode::Immediate
			}
		);
		assert!(audio.calls().is_empty());
	}

	#[test]
	fn the_recording_backend_behaves_like_the_silent_one() {
		let mut audio = Recording::new();
		let id = audio.play("event:/World/Ambiance", Placement::Screen, &[]);
		audio.set_pitch(id, 2.0);
		assert_eq!(audio.silent().sound_pitch(id), Some(2.0));
		assert_eq!(audio.info().kind, BackendKind::Recording);
	}
}
