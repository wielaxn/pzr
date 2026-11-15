//! The Studio half of [`Sys`]: banks, events, instances, parameters, listeners and the mix.

use std::ffi::{CString, c_char, c_int};
use std::path::Path;

use super::mapped_file::MappedFile;
use super::marker_callback;
use super::types::*;
use super::{
	CODE_OURS_BAD_TEXT, CODE_OURS_TEXT_TOO_LONG, FmodError, Sys, c_text, handle_from, text_at,
	text_in,
};
use crate::logic::catalogue::{EventInfo, ParameterFlags, ParameterInfo, ParameterKind};
use crate::logic::pose::{Pose, Vec3};
use crate::logic::sound_backend::StopMode;

/// Where an event instance is in its life, as the client needs to know it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstanceState {
	/// Starting, playing, sustaining or stopping.
	Alive,
	/// Ended: the client releases it.
	Stopped,
	/// FMOD does not know the handle any more.
	Gone,
}

/// Bytes reserved for a path FMOD writes out; the longest path in the pinned banks is 73 characters.
const TEXT_CAPACITY: usize = 512;

/// "Ignore the parameter's seek speed" off: a value moves at the speed the event's author set.
const IGNORE_SEEK_SPEED_OFF: FmodBool = 0;

fn vector_of(vector: Vec3) -> Vector {
	Vector {
		x: vector.x,
		y: vector.y,
		z: vector.z,
	}
}

/// A pose in the layout FMOD takes.
pub fn attributes_of(pose: &Pose) -> Attributes3d {
	Attributes3d {
		position: vector_of(pose.position),
		velocity: vector_of(pose.velocity),
		forward: vector_of(pose.forward),
		up: vector_of(pose.up),
	}
}

fn stop_mode_of(mode: StopMode) -> c_int {
	match mode {
		StopMode::Fade => STOP_ALLOW_FADE_OUT,
		StopMode::Immediate => STOP_IMMEDIATE,
	}
}

fn text_of(
	function: &'static str,
	text: &str,
) -> Result<CString, FmodError> {
	c_text(text).ok_or(FmodError {
		function,
		code: CODE_OURS_BAD_TEXT,
	})
}

/// Reads handles FMOD lists into a vector: `fill` gets the array, its capacity and a place for the count written.
fn collect_handles<T>(
	count: c_int,
	fill: impl FnOnce(*mut *mut T, c_int, *mut c_int) -> Result<(), FmodError>,
) -> Result<Vec<Handle<T>>, FmodError> {
	let capacity = usize::try_from(count).unwrap_or(0);
	if capacity == 0 {
		return Ok(Vec::new());
	}
	let mut addresses: Vec<*mut T> = vec![std::ptr::null_mut(); capacity];
	let mut written: c_int = 0;
	fill(addresses.as_mut_ptr(), count, &mut written)?;
	let written = usize::try_from(written).unwrap_or(0);
	Ok(addresses.into_iter().take(written).filter_map(Handle::from_address).collect())
}

/// Reads a text FMOD writes into a buffer.
fn read_text(
	function: &'static str,
	fill: impl FnOnce(*mut c_char, c_int, *mut c_int) -> Result<(), FmodError>,
) -> Result<String, FmodError> {
	let mut buffer = vec![0u8; TEXT_CAPACITY];
	let mut retrieved: c_int = 0;
	fill(buffer.as_mut_ptr().cast(), TEXT_CAPACITY as c_int, &mut retrieved)?;
	let fits = usize::try_from(retrieved).is_ok_and(|length| length <= TEXT_CAPACITY);
	if !fits {
		return Err(FmodError {
			function,
			code: CODE_OURS_TEXT_TOO_LONG,
		});
	}
	Ok(text_in(&buffer))
}

fn parameter_info(description: &ParameterDescription) -> ParameterInfo {
	// SAFETY: FMOD filled `name` with a pointer to a NUL-terminated string it owns while the banks are loaded; it is copied here,
	// right after the call that produced the description.
	let name = unsafe { text_at(description.name) };
	ParameterInfo {
		name,
		kind: ParameterKind::from_raw(description.kind),
		flags: ParameterFlags(description.flags),
		minimum: description.minimum,
		maximum: description.maximum,
		default: description.default_value,
	}
}

impl Sys {
	/// Runs the Studio and core update; once per frame.
	pub fn update(&self) -> Result<(), FmodError> {
		fmod_call!(self.table, studio_system_update(self.studio.address()))
	}

	/// Waits until the commands queued so far have been carried out.
	pub fn flush_commands(&self) -> Result<(), FmodError> {
		fmod_call!(self.table, studio_system_flush_commands(self.studio.address()))
	}

	/// Loads a bank file. The strings bank must be loaded for paths to resolve.
	///
	/// The file is mapped into memory and FMOD points the bank's sample data into the mapping, so the samples are not copied into the heap
	/// when the game asks for them (380 MB for the pinned banks); a bank that cannot be mapped is loaded from its file the plain way.
	// pzr:opt D380 a bank file is loaded through a read-only memory map, in place, not as a file whose sample data FMOD copies into the heap; every sound is the same data (the audio_trace harness is equal)
	pub fn load_bank(
		&mut self,
		path: &str,
	) -> Result<Handle<Bank>, FmodError> {
		match self.load_bank_in_place(path) {
			Some(bank) => Ok(bank),
			None => self.load_bank_from_file(path),
		}
	}

	/// The bank through a mapping of its file; none when the file cannot be mapped or FMOD refuses the memory (the caller then reads the file).
	fn load_bank_in_place(
		&mut self,
		path: &str,
	) -> Option<Handle<Bank>> {
		let mapping = MappedFile::open(Path::new(path)).ok()?;
		let length = c_int::try_from(mapping.length()).ok()?;
		let mut bank: *mut Bank = std::ptr::null_mut();
		if let Some(tracer) = self.table.tracer() {
			tracer.name_next_call(path);
		}
		let loaded = fmod_call!(
			self.table,
			studio_system_load_bank_memory(
				self.studio.address(),
				mapping.address(),
				length,
				LOAD_BANK_MEMORY_POINT,
				LOAD_BANK_NORMAL,
				&mut bank
			)
		);
		let bank =
			loaded.ok().and_then(|()| handle_from("studio_system_load_bank_memory", bank).ok());
		match bank {
			Some(bank) => {
				self.mapped_banks.push(mapping);
				Some(bank)
			}
			None => {
				mapping.unmap();
				None
			}
		}
	}

	fn load_bank_from_file(
		&self,
		path: &str,
	) -> Result<Handle<Bank>, FmodError> {
		let path = text_of("studio_system_load_bank_file", path)?;
		let mut bank: *mut Bank = std::ptr::null_mut();
		fmod_call!(
			self.table,
			studio_system_load_bank_file(
				self.studio.address(),
				path.as_ptr(),
				LOAD_BANK_NORMAL,
				&mut bank
			)
		)?;
		handle_from("studio_system_load_bank_file", bank)
	}

	/// Every loaded bank.
	pub fn banks(&self) -> Result<Vec<Handle<Bank>>, FmodError> {
		let studio = self.studio.address();
		let mut count: c_int = 0;
		fmod_call!(self.table, studio_system_get_bank_count(studio, &mut count))?;
		collect_handles(count, |array, capacity, written| {
			fmod_call!(self.table, studio_system_get_bank_list(studio, array, capacity, written))
		})
	}

	/// The events a bank holds.
	pub fn bank_events(
		&self,
		bank: Handle<Bank>,
	) -> Result<Vec<Handle<EventDescription>>, FmodError> {
		let mut count: c_int = 0;
		fmod_call!(self.table, bank_get_event_count(bank.address(), &mut count))?;
		collect_handles(count, |array, capacity, written| {
			fmod_call!(self.table, bank_get_event_list(bank.address(), array, capacity, written))
		})
	}

	/// The buses a bank holds.
	pub fn bank_buses(
		&self,
		bank: Handle<Bank>,
	) -> Result<Vec<Handle<Bus>>, FmodError> {
		let mut count: c_int = 0;
		fmod_call!(self.table, bank_get_bus_count(bank.address(), &mut count))?;
		collect_handles(count, |array, capacity, written| {
			fmod_call!(self.table, bank_get_bus_list(bank.address(), array, capacity, written))
		})
	}

	/// The user-volume handles a bank holds.
	pub fn bank_vcas(
		&self,
		bank: Handle<Bank>,
	) -> Result<Vec<Handle<Vca>>, FmodError> {
		let mut count: c_int = 0;
		fmod_call!(self.table, bank_get_vca_count(bank.address(), &mut count))?;
		collect_handles(count, |array, capacity, written| {
			fmod_call!(self.table, bank_get_vca_list(bank.address(), array, capacity, written))
		})
	}

	/// How many path strings a bank holds.
	pub fn bank_string_count(
		&self,
		bank: Handle<Bank>,
	) -> Result<usize, FmodError> {
		let mut count: c_int = 0;
		fmod_call!(self.table, bank_get_string_count(bank.address(), &mut count))?;
		Ok(usize::try_from(count).unwrap_or(0))
	}

	/// The path of an event; none for an event that has no path.
	pub fn event_path(
		&self,
		event: Handle<EventDescription>,
	) -> Option<String> {
		read_text("event_description_get_path", |buffer, size, retrieved| {
			fmod_call!(
				self.table,
				event_description_get_path(event.address(), buffer, size, retrieved)
			)
		})
		.ok()
	}

	/// The path of a bus.
	pub fn bus_path(
		&self,
		bus: Handle<Bus>,
	) -> Option<String> {
		read_text("bus_get_path", |buffer, size, retrieved| {
			fmod_call!(self.table, bus_get_path(bus.address(), buffer, size, retrieved))
		})
		.ok()
	}

	/// The path of a user-volume handle.
	pub fn vca_path(
		&self,
		vca: Handle<Vca>,
	) -> Option<String> {
		read_text("vca_get_path", |buffer, size, retrieved| {
			fmod_call!(self.table, vca_get_path(vca.address(), buffer, size, retrieved))
		})
		.ok()
	}

	/// Asks for the sample data of an event to be loaded in the background, so that an instance started later does not wait for its samples
	/// (the stock asks for every event of the banks at start, spec/audio/ui.md UA34: an instance's `STARTING` then lasts two or three frames).
	pub fn load_event_sample_data(
		&self,
		event: Handle<EventDescription>,
	) -> Result<(), FmodError> {
		fmod_call!(self.table, event_description_load_sample_data(event.address()))
	}

	/// What the banks say about an event. A fact FMOD will not tell is read as false or zero.
	pub fn event_info(
		&self,
		event: Handle<EventDescription>,
		path: String,
	) -> EventInfo {
		let address = event.address();
		let table = &self.table;
		let flag = |read: &dyn Fn(*mut FmodBool) -> Result<(), FmodError>| {
			let mut value: FmodBool = 0;
			read(&mut value).is_ok() && value != 0
		};
		let mut length_ms: c_int = 0;
		let _ = fmod_call!(table, event_description_get_length(address, &mut length_ms));
		let (mut min_distance, mut max_distance) = (0.0f32, 0.0f32);
		let _ = fmod_call!(
			table,
			event_description_get_min_max_distance(address, &mut min_distance, &mut max_distance)
		);
		EventInfo {
			path,
			is_3d: flag(&|out| fmod_call!(table, event_description_is_3d(address, out))),
			is_one_shot: flag(&|out| fmod_call!(table, event_description_is_oneshot(address, out))),
			is_snapshot: flag(&|out| {
				fmod_call!(table, event_description_is_snapshot(address, out))
			}),
			is_stream: flag(&|out| fmod_call!(table, event_description_is_stream(address, out))),
			has_sustain_point: flag(&|out| {
				fmod_call!(table, event_description_has_sustain_point(address, out))
			}),
			length_ms,
			min_distance,
			max_distance,
			parameters: self.event_parameters(event),
		}
	}

	fn event_parameters(
		&self,
		event: Handle<EventDescription>,
	) -> Vec<ParameterInfo> {
		let mut count: c_int = 0;
		if fmod_call!(
			self.table,
			event_description_get_parameter_description_count(event.address(), &mut count)
		)
		.is_err()
		{
			return Vec::new();
		}
		(0..count)
			.filter_map(|index| {
				let mut description = ParameterDescription::empty();
				fmod_call!(
					self.table,
					event_description_get_parameter_description_by_index(
						event.address(),
						index,
						&mut description
					)
				)
				.ok()?;
				Some(parameter_info(&description))
			})
			.collect()
	}

	/// The parameters shared by all events.
	pub fn global_parameters(&self) -> Result<Vec<ParameterInfo>, FmodError> {
		let studio = self.studio.address();
		let mut count: c_int = 0;
		fmod_call!(self.table, studio_system_get_parameter_description_count(studio, &mut count))?;
		let capacity = usize::try_from(count).unwrap_or(0);
		let mut descriptions = vec![ParameterDescription::empty(); capacity];
		let mut written: c_int = 0;
		if capacity > 0 {
			fmod_call!(
				self.table,
				studio_system_get_parameter_description_list(
					studio,
					descriptions.as_mut_ptr(),
					count,
					&mut written
				)
			)?;
		}
		let written = usize::try_from(written).unwrap_or(0);
		Ok(descriptions.iter().take(written).map(parameter_info).collect())
	}

	/// Looks an event up by its path.
	pub fn find_event(
		&self,
		path: &str,
	) -> Result<Handle<EventDescription>, FmodError> {
		let text = text_of("studio_system_get_event", path)?;
		let mut event: *mut EventDescription = std::ptr::null_mut();
		fmod_call!(
			self.table,
			studio_system_get_event(self.studio.address(), text.as_ptr(), &mut event)
		)?;
		handle_from("studio_system_get_event", event)
	}

	/// Looks a bus up by its path (`bus:/` is the master bus).
	pub fn find_bus(
		&self,
		path: &str,
	) -> Result<Handle<Bus>, FmodError> {
		let text = text_of("studio_system_get_bus", path)?;
		let mut bus: *mut Bus = std::ptr::null_mut();
		fmod_call!(
			self.table,
			studio_system_get_bus(self.studio.address(), text.as_ptr(), &mut bus)
		)?;
		handle_from("studio_system_get_bus", bus)
	}

	/// Looks a user-volume handle up by its path.
	pub fn find_vca(
		&self,
		path: &str,
	) -> Result<Handle<Vca>, FmodError> {
		let text = text_of("studio_system_get_vca", path)?;
		let mut vca: *mut Vca = std::ptr::null_mut();
		fmod_call!(
			self.table,
			studio_system_get_vca(self.studio.address(), text.as_ptr(), &mut vca)
		)?;
		handle_from("studio_system_get_vca", vca)
	}

	/// Makes a new instance of an event, not started yet.
	pub fn create_instance(
		&self,
		event: Handle<EventDescription>,
	) -> Result<Handle<EventInstance>, FmodError> {
		let mut instance: *mut EventInstance = std::ptr::null_mut();
		fmod_call!(self.table, event_description_create_instance(event.address(), &mut instance))?;
		handle_from("event_description_create_instance", instance)
	}

	/// Starts an instance.
	pub fn start_instance(
		&self,
		instance: Handle<EventInstance>,
	) -> Result<(), FmodError> {
		fmod_call!(self.table, event_instance_start(instance.address()))
	}

	/// Stops an instance.
	pub fn stop_instance(
		&self,
		instance: Handle<EventInstance>,
		mode: StopMode,
	) -> Result<(), FmodError> {
		fmod_call!(self.table, event_instance_stop(instance.address(), stop_mode_of(mode)))
	}

	/// Marks an instance to be freed as soon as it stops; the handle stays usable until then.
	pub fn release_instance(
		&self,
		instance: Handle<EventInstance>,
	) -> Result<(), FmodError> {
		fmod_call!(self.table, event_instance_release(instance.address()))
	}

	/// Where an instance is in its life. A handle FMOD no longer knows is gone.
	pub fn instance_state(
		&self,
		instance: Handle<EventInstance>,
	) -> InstanceState {
		let mut state: c_int = 0;
		let known = fmod_call!(
			self.table,
			event_instance_get_playback_state(instance.address(), &mut state)
		);
		match (known, state) {
			(Err(_), _) => InstanceState::Gone,
			(Ok(()), PLAYBACK_STOPPED) => InstanceState::Stopped,
			(Ok(()), _) => InstanceState::Alive,
		}
	}

	/// Places an instance.
	pub fn set_instance_pose(
		&self,
		instance: Handle<EventInstance>,
		pose: &Pose,
	) -> Result<(), FmodError> {
		let attributes = attributes_of(pose);
		fmod_call!(self.table, event_instance_set_3d_attributes(instance.address(), &attributes))
	}

	/// Sets a parameter of an instance by name.
	pub fn set_instance_parameter(
		&self,
		instance: Handle<EventInstance>,
		name: &str,
		value: f32,
	) -> Result<(), FmodError> {
		let name = text_of("event_instance_set_parameter_by_name", name)?;
		fmod_call!(
			self.table,
			event_instance_set_parameter_by_name(
				instance.address(),
				name.as_ptr(),
				value,
				IGNORE_SEEK_SPEED_OFF
			)
		)
	}

	/// Sets the volume of an instance.
	pub fn set_instance_volume(
		&self,
		instance: Handle<EventInstance>,
		volume: f32,
	) -> Result<(), FmodError> {
		fmod_call!(self.table, event_instance_set_volume(instance.address(), volume))
	}

	/// Sets the pitch of an instance.
	pub fn set_instance_pitch(
		&self,
		instance: Handle<EventInstance>,
		pitch: f32,
	) -> Result<(), FmodError> {
		fmod_call!(self.table, event_instance_set_pitch(instance.address(), pitch))
	}

	/// Moves an instance to a time in its timeline.
	pub fn set_instance_timeline(
		&self,
		instance: Handle<EventInstance>,
		milliseconds: u32,
	) -> Result<(), FmodError> {
		let position = c_int::try_from(milliseconds).unwrap_or(c_int::MAX);
		fmod_call!(self.table, event_instance_set_timeline_position(instance.address(), position))
	}

	/// Lets an instance go on from a sustain point.
	pub fn key_off_instance(
		&self,
		instance: Handle<EventInstance>,
	) -> Result<(), FmodError> {
		fmod_call!(self.table, event_instance_key_off(instance.address()))
	}

	/// Sets how many listeners there are.
	pub fn set_listener_count(
		&self,
		count: u8,
	) -> Result<(), FmodError> {
		fmod_call!(
			self.table,
			studio_system_set_num_listeners(self.studio.address(), c_int::from(count))
		)
	}

	/// Places one listener.
	pub fn set_listener_pose(
		&self,
		index: u8,
		pose: &Pose,
	) -> Result<(), FmodError> {
		let attributes = attributes_of(pose);
		fmod_call!(
			self.table,
			studio_system_set_listener_attributes(
				self.studio.address(),
				c_int::from(index),
				&attributes,
				std::ptr::null()
			)
		)
	}

	/// The id of a parameter shared by all events, by its name.
	pub fn global_parameter_id(
		&self,
		name: &str,
	) -> Result<ParameterId, FmodError> {
		let text = text_of("studio_system_get_parameter_description_by_name", name)?;
		let mut description = ParameterDescription::empty();
		fmod_call!(
			self.table,
			studio_system_get_parameter_description_by_name(
				self.studio.address(),
				text.as_ptr(),
				&mut description
			)
		)?;
		Ok(description.id)
	}

	/// Sets a parameter shared by all events, by its id.
	pub fn set_global_parameter(
		&self,
		id: ParameterId,
		value: f32,
	) -> Result<(), FmodError> {
		fmod_call!(
			self.table,
			studio_system_set_parameter_by_id(
				self.studio.address(),
				id,
				value,
				IGNORE_SEEK_SPEED_OFF
			)
		)
	}

	/// Asks to be told of an instance's timeline markers and its end: the callback gets the markers' names and places.
	pub fn watch_instance_markers(
		&self,
		instance: Handle<EventInstance>,
	) -> Result<(), FmodError> {
		fmod_call!(
			self.table,
			event_instance_set_callback(
				instance.address(),
				Some(marker_callback::on_event),
				marker_callback::EVENT_MASK
			)
		)
	}

	/// Sets a user-volume handle.
	pub fn set_vca_volume(
		&self,
		vca: Handle<Vca>,
		volume: f32,
	) -> Result<(), FmodError> {
		fmod_call!(self.table, vca_set_volume(vca.address(), volume))
	}

	/// Sets the volume of a bus.
	pub fn set_bus_volume(
		&self,
		bus: Handle<Bus>,
		volume: f32,
	) -> Result<(), FmodError> {
		fmod_call!(self.table, bus_set_volume(bus.address(), volume))
	}

	/// Pauses or resumes everything on a bus.
	pub fn set_bus_paused(
		&self,
		bus: Handle<Bus>,
		paused: bool,
	) -> Result<(), FmodError> {
		fmod_call!(self.table, bus_set_paused(bus.address(), FmodBool::from(paused)))
	}
}
