//! The audio thread's side: owns the started FMOD system and every handle, and carries out [`Command`]s one at a time.
//!
//! Plain safe code over [`Sys`]. It never leaves its thread, so the handles it holds (raw addresses) never cross threads.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::Ordering;

use super::commands::{Command, Shared, locked};
use super::sys::{
	Bus, Channel, ChannelGroup, EventDescription, EventInstance, FmodError, FunctionTable, Handle,
	OpenError, RESULT_EVENT_NOT_FOUND, Stream, Sys, Vca,
};
use crate::logic::catalogue::EventCatalogue;
use crate::logic::ids::SoundId;
use crate::logic::sound_backend::{BankLoad, BankReport, FmodInfo, FmodOutput, Placement};

/// The path of the master bus, which carries the master volume and the global pause.
const MASTER_BUS_PATH: &str = "bus:/";

/// Whether the thread goes on after a command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Flow {
	Continue,
	Stop,
}

/// A loose file playing.
struct StreamVoice {
	stream: Stream,
	channel: Handle<Channel>,
}

/// The FMOD system and what the audio thread keeps for it.
pub(super) struct Engine {
	sys: Sys,
	shared: Arc<Shared>,
	events: HashMap<String, Handle<EventDescription>>,
	instances: HashMap<SoundId, Handle<EventInstance>>,
	streams: HashMap<SoundId, StreamVoice>,
	groups: HashMap<String, Handle<ChannelGroup>>,
	buses: HashMap<String, Handle<Bus>>,
	vcas: HashMap<String, Handle<Vca>>,
}

impl Engine {
	/// Starts FMOD from a resolved table.
	pub fn start(
		table: FunctionTable,
		output: FmodOutput,
		shared: Arc<Shared>,
	) -> Result<Engine, OpenError> {
		let sys = Sys::open(table, output)?;
		Ok(Engine {
			sys,
			shared,
			events: HashMap::new(),
			instances: HashMap::new(),
			streams: HashMap::new(),
			groups: HashMap::new(),
			buses: HashMap::new(),
			vcas: HashMap::new(),
		})
	}

	/// What the library said about itself at start.
	pub fn info(
		&self,
		output: FmodOutput,
	) -> FmodInfo {
		let version = self.sys.version();
		FmodInfo {
			version: version.text(),
			build: version.build,
			output,
		}
	}

	/// Carries out one request.
	pub fn handle(
		&mut self,
		command: Command,
	) -> Flow {
		match command {
			Command::Play {
				id,
				event,
				placement,
				parameters,
			} => self.play(id, &event, placement, &parameters),
			Command::PlayStream {
				id,
				file,
				group,
				looped,
			} => self.play_stream(id, &file.to_string_lossy(), &group, looped),
			Command::Stop {
				id,
				mode,
			} => self.with_instance(id, |sys, instance| sys.stop_instance(instance, mode)),
			Command::SetPose {
				id,
				pose,
			} => self.with_instance(id, |sys, instance| sys.set_instance_pose(instance, &pose)),
			Command::SetParameter {
				id,
				name,
				value,
			} => self.with_instance(id, |sys, instance| {
				sys.set_instance_parameter(instance, &name, value)
			}),
			Command::SetVolume {
				id,
				volume,
			} => self.set_volume(id, volume),
			Command::SetPitch {
				id,
				pitch,
			} => self.with_instance(id, |sys, instance| sys.set_instance_pitch(instance, pitch)),
			Command::SetTimeline {
				id,
				milliseconds,
			} => self.with_instance(id, |sys, instance| {
				sys.set_instance_timeline(instance, milliseconds)
			}),
			Command::KeyOff {
				id,
			} => self.with_instance(id, |sys, instance| sys.key_off_instance(instance)),
			Command::SetListenerCount {
				count,
			} => self.note(self.sys.set_listener_count(count)),
			Command::SetListener {
				index,
				pose,
			} => self.note(self.sys.set_listener_pose(index, &pose)),
			Command::SetGlobal {
				name,
				value,
			} => self.note(self.sys.set_global_parameter(&name, value)),
			Command::SetVca {
				path,
				volume,
			} => self.set_vca(&path, volume),
			Command::SetBusVolume {
				path,
				volume,
			} => self.set_bus_volume(&path, volume),
			Command::SetMasterVolume {
				volume,
			} => self.set_bus_volume(MASTER_BUS_PATH, volume),
			Command::Pause {
				paused,
			} => self.pause(paused),
			Command::SetGroupVolume {
				group,
				volume,
			} => self.set_group_volume(&group, volume),
			Command::Update => self.update(),
			Command::LoadBanks {
				paths,
				reply,
			} => {
				let report = self.load_banks(&paths);
				let _ = reply.send(report);
			}
			Command::Shutdown => return Flow::Stop,
		}
		Flow::Continue
	}

	/// Stops everything and lets go of the libraries.
	pub fn shutdown(mut self) {
		self.stop_everything();
		self.sys.shutdown();
	}

	fn stop_everything(&mut self) {
		for (_, voice) in self.streams.drain() {
			let _ = self.sys.stop_channel(voice.channel);
			let _ = self.sys.release_stream(voice.stream);
		}
		for (_, group) in self.groups.drain() {
			let _ = self.sys.release_group(group);
		}
	}

	fn note(
		&self,
		result: Result<(), FmodError>,
	) {
		if let Err(error) = result {
			self.shared.note_error(error.to_string());
		}
	}

	fn with_instance(
		&self,
		id: SoundId,
		call: impl FnOnce(&Sys, Handle<EventInstance>) -> Result<(), FmodError>,
	) {
		let Some(&instance) = self.instances.get(&id) else {
			return;
		};
		self.note(call(&self.sys, instance));
	}

	fn event_description(
		&mut self,
		path: &str,
	) -> Result<Handle<EventDescription>, FmodError> {
		if let Some(&event) = self.events.get(path) {
			return Ok(event);
		}
		let event = self.sys.find_event(path)?;
		self.events.insert(path.to_owned(), event);
		Ok(event)
	}

	fn play(
		&mut self,
		id: SoundId,
		event: &str,
		placement: Placement,
		parameters: &[(String, f32)],
	) {
		match self.start_event(event, placement, parameters) {
			Ok(instance) => {
				self.instances.insert(id, instance);
			}
			Err(error) => {
				self.shared.sound_ended(id);
				self.note_play_failure(event, error);
			}
		}
	}

	fn note_play_failure(
		&self,
		event: &str,
		error: FmodError,
	) {
		if error.code == RESULT_EVENT_NOT_FOUND {
			self.shared.unknown_events.fetch_add(1, Ordering::Relaxed);
			return;
		}
		self.shared.note_error(format!("playing {event}: {error}"));
	}

	fn start_event(
		&mut self,
		event: &str,
		placement: Placement,
		parameters: &[(String, f32)],
	) -> Result<Handle<EventInstance>, FmodError> {
		let description = self.event_description(event)?;
		let instance = self.sys.create_instance(description)?;
		if let Placement::World(pose) = placement {
			self.note(self.sys.set_instance_pose(instance, &pose));
		}
		for (name, value) in parameters {
			self.note(self.sys.set_instance_parameter(instance, name, *value));
		}
		self.sys.start_instance(instance)?;
		// Released after the start: FMOD frees the instance when it stops, and the handle stays usable until then.
		self.note(self.sys.release_instance(instance));
		Ok(instance)
	}

	fn set_volume(
		&mut self,
		id: SoundId,
		volume: f32,
	) {
		if let Some(&instance) = self.instances.get(&id) {
			self.note(self.sys.set_instance_volume(instance, volume));
		}
	}

	fn play_stream(
		&mut self,
		id: SoundId,
		file: &str,
		group: &str,
		looped: bool,
	) {
		match self.start_stream(file, group, looped) {
			Ok(voice) => {
				self.streams.insert(id, voice);
			}
			Err(error) => {
				self.shared.sound_ended(id);
				self.shared.note_error(format!("streaming {file}: {error}"));
			}
		}
	}

	fn start_stream(
		&mut self,
		file: &str,
		group: &str,
		looped: bool,
	) -> Result<StreamVoice, FmodError> {
		let group = self.group(group)?;
		let stream = self.sys.open_stream(file, looped)?;
		match self.sys.play_stream(&stream, group) {
			Ok(channel) => Ok(StreamVoice {
				stream,
				channel,
			}),
			Err(error) => {
				self.note(self.sys.release_stream(stream));
				Err(error)
			}
		}
	}

	fn group(
		&mut self,
		name: &str,
	) -> Result<Handle<ChannelGroup>, FmodError> {
		if let Some(&group) = self.groups.get(name) {
			return Ok(group);
		}
		let group = self.sys.create_group(name)?;
		self.groups.insert(name.to_owned(), group);
		Ok(group)
	}

	fn set_group_volume(
		&mut self,
		name: &str,
		volume: f32,
	) {
		match self.group(name) {
			Ok(group) => self.note(self.sys.set_group_volume(group, volume)),
			Err(error) => self.shared.note_error(error.to_string()),
		}
	}

	fn bus(
		&mut self,
		path: &str,
	) -> Result<Handle<Bus>, FmodError> {
		if let Some(&bus) = self.buses.get(path) {
			return Ok(bus);
		}
		let bus = self.sys.find_bus(path)?;
		self.buses.insert(path.to_owned(), bus);
		Ok(bus)
	}

	fn set_bus_volume(
		&mut self,
		path: &str,
		volume: f32,
	) {
		match self.bus(path) {
			Ok(bus) => self.note(self.sys.set_bus_volume(bus, volume)),
			Err(error) => self.shared.note_error(error.to_string()),
		}
	}

	fn set_vca(
		&mut self,
		path: &str,
		volume: f32,
	) {
		let vca = match self.vcas.get(path) {
			Some(&vca) => Ok(vca),
			None => self.sys.find_vca(path),
		};
		match vca {
			Ok(vca) => {
				self.vcas.insert(path.to_owned(), vca);
				self.note(self.sys.set_vca_volume(vca, volume));
			}
			Err(error) => self.shared.note_error(error.to_string()),
		}
	}

	fn pause(
		&mut self,
		paused: bool,
	) {
		match self.bus(MASTER_BUS_PATH) {
			Ok(bus) => self.note(self.sys.set_bus_paused(bus, paused)),
			Err(error) => self.shared.note_error(error.to_string()),
		}
	}

	/// The per-frame update: run FMOD, then notice which sounds ended.
	fn update(&mut self) {
		self.note(self.sys.update());
		self.shared.updates.fetch_add(1, Ordering::Relaxed);
		self.reap_ended_sounds();
	}

	fn reap_ended_sounds(&mut self) {
		let sys = &self.sys;
		let shared = &self.shared;
		self.instances.retain(|id, instance| {
			let ended = sys.instance_is_stopped(*instance);
			if ended {
				shared.sound_ended(*id);
			}
			!ended
		});
		let finished: Vec<SoundId> = self
			.streams
			.iter()
			.filter(|(_, voice)| !sys.channel_is_playing(voice.channel))
			.map(|(id, _)| *id)
			.collect();
		for id in finished {
			if let Some(voice) = self.streams.remove(&id) {
				self.note(self.sys.release_stream(voice.stream));
			}
			self.shared.sound_ended(id);
		}
	}

	/// Loads the banks in order, then reads what they hold into a new catalogue and publishes it.
	fn load_banks(
		&mut self,
		paths: &[std::path::PathBuf],
	) -> BankReport {
		let banks = paths
			.iter()
			.map(|path| BankLoad {
				path: path.clone(),
				error: self
					.sys
					.load_bank(&path.to_string_lossy())
					.err()
					.map(|error| error.to_string()),
			})
			.collect();
		self.note(self.sys.flush_commands());
		let catalogue = self.read_catalogue();
		let counts = catalogue.counts();
		*locked(&self.shared.catalogue) = Arc::new(catalogue);
		BankReport {
			banks,
			counts,
		}
	}

	fn read_catalogue(&self) -> EventCatalogue {
		let mut catalogue = EventCatalogue::new();
		for bank in self.sys.banks().unwrap_or_default() {
			catalogue.record_bank(self.sys.bank_string_count(bank).unwrap_or(0));
			for event in self.sys.bank_events(bank).unwrap_or_default() {
				let info = self.sys.event_path(event).map(|path| self.sys.event_info(event, path));
				catalogue.record_event(info);
			}
			for path in self
				.sys
				.bank_buses(bank)
				.unwrap_or_default()
				.into_iter()
				.filter_map(|bus| self.sys.bus_path(bus))
			{
				catalogue.record_bus(path);
			}
			for path in self
				.sys
				.bank_vcas(bank)
				.unwrap_or_default()
				.into_iter()
				.filter_map(|vca| self.sys.vca_path(vca))
			{
				catalogue.record_vca(path);
			}
		}
		catalogue.set_global_parameters(self.sys.global_parameters().unwrap_or_default());
		catalogue
	}
}
