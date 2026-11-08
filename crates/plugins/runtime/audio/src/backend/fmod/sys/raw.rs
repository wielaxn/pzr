//! The core half of [`Sys`]: loose sound files streamed on channel groups (loose music and radio files, which the banks do
//! not hold).

use std::ffi::CString;

use super::types::*;
use super::{CODE_OURS_BAD_TEXT, FmodError, Sys, c_text, handle_from};

/// A loose file opened as a stream. FMOD may keep the file name it was given, so the name lives as long as the stream.
pub struct Stream {
	sound: Handle<Sound>,
	_file_name: CString,
}

/// A paused flag of "false": the sound starts at once.
const START_AT_ONCE: FmodBool = 0;

impl Sys {
	/// Makes a named channel group with its own volume.
	pub fn create_group(
		&self,
		name: &str,
	) -> Result<Handle<ChannelGroup>, FmodError> {
		let name = c_text(name).ok_or(FmodError {
			function: "system_create_channel_group",
			code: CODE_OURS_BAD_TEXT,
		})?;
		let mut group: *mut ChannelGroup = std::ptr::null_mut();
		fmod_call!(
			self.table,
			system_create_channel_group(self.core.address(), name.as_ptr(), &mut group)
		)?;
		handle_from("system_create_channel_group", group)
	}

	/// Opens a loose file for streaming; flat (not positional), looping or not.
	pub fn open_stream(
		&self,
		file: &str,
		looped: bool,
	) -> Result<Stream, FmodError> {
		let file_name = c_text(file).ok_or(FmodError {
			function: "system_create_stream",
			code: CODE_OURS_BAD_TEXT,
		})?;
		let loop_mode = if looped {
			MODE_LOOP_NORMAL
		} else {
			MODE_LOOP_OFF
		};
		let mode = MODE_2D | MODE_CREATE_STREAM | loop_mode;
		let mut sound: *mut Sound = std::ptr::null_mut();
		fmod_call!(
			self.table,
			system_create_stream(
				self.core.address(),
				file_name.as_ptr(),
				mode,
				std::ptr::null_mut(),
				&mut sound
			)
		)?;
		let sound = handle_from("system_create_stream", sound)?;
		Ok(Stream {
			sound,
			_file_name: file_name,
		})
	}

	/// Starts a stream on a group.
	pub fn play_stream(
		&self,
		stream: &Stream,
		group: Handle<ChannelGroup>,
	) -> Result<Handle<Channel>, FmodError> {
		let mut channel: *mut Channel = std::ptr::null_mut();
		fmod_call!(
			self.table,
			system_play_sound(
				self.core.address(),
				stream.sound.address(),
				group.address(),
				START_AT_ONCE,
				&mut channel
			)
		)?;
		handle_from("system_play_sound", channel)
	}

	/// Whether a channel is still playing. A channel FMOD no longer knows is not.
	pub fn channel_is_playing(
		&self,
		channel: Handle<Channel>,
	) -> bool {
		let mut playing: FmodBool = 0;
		let known = fmod_call!(self.table, channel_is_playing(channel.address(), &mut playing));
		known.is_ok() && playing != 0
	}

	/// Stops a channel.
	pub fn stop_channel(
		&self,
		channel: Handle<Channel>,
	) -> Result<(), FmodError> {
		fmod_call!(self.table, channel_stop(channel.address()))
	}

	/// Sets the volume of a channel group.
	pub fn set_group_volume(
		&self,
		group: Handle<ChannelGroup>,
		volume: f32,
	) -> Result<(), FmodError> {
		fmod_call!(self.table, channel_group_set_volume(group.address(), volume))
	}

	/// Stops everything playing on a group.
	pub fn stop_group(
		&self,
		group: Handle<ChannelGroup>,
	) -> Result<(), FmodError> {
		fmod_call!(self.table, channel_group_stop(group.address()))
	}

	/// Pauses or resumes a group.
	pub fn set_group_paused(
		&self,
		group: Handle<ChannelGroup>,
		paused: bool,
	) -> Result<(), FmodError> {
		fmod_call!(self.table, channel_group_set_paused(group.address(), FmodBool::from(paused)))
	}

	/// Frees a stream. Its channels must be stopped first.
	pub fn release_stream(
		&self,
		stream: Stream,
	) -> Result<(), FmodError> {
		fmod_call!(self.table, sound_release(stream.sound.address()))
	}

	/// Frees a group.
	pub fn release_group(
		&self,
		group: Handle<ChannelGroup>,
	) -> Result<(), FmodError> {
		fmod_call!(self.table, channel_group_release(group.address()))
	}

	/// The length of a stream in milliseconds.
	pub fn stream_length_ms(
		&self,
		stream: &Stream,
	) -> Result<u32, FmodError> {
		let mut length: std::ffi::c_uint = 0;
		fmod_call!(
			self.table,
			sound_get_length(stream.sound.address(), &mut length, TIME_UNIT_MS)
		)?;
		Ok(length)
	}
}
