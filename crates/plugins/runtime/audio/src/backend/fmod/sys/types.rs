//! Our own declarations of the FMOD types the 159 functions use, written from FMOD's public API reference.
//! Handles are opaque; structs are `repr(C)` in the documented field order. Nothing here is copied from a vendor header.

use std::ffi::{c_char, c_int, c_uint, c_void};
use std::ptr::NonNull;

/// What every FMOD function answers: 0 is success, anything else an error code.
pub type FmodResult = c_int;

/// FMOD's boolean in arguments and outputs: 0 is false.
pub type FmodBool = c_int;

/// The answer of a successful call.
pub const RESULT_OK: FmodResult = 0;

/// The header-mismatch answer of a create call: the library's major or minor differs from the header version given
/// (measured, spec/audio/fmod-runtime.md V1).
pub const RESULT_HEADER_MISMATCH: FmodResult = 20;

/// The answer of a lookup by path for a path no loaded bank holds: "event not found" (measured, spec/audio/fmod-runtime.md A1).
pub const RESULT_EVENT_NOT_FOUND: FmodResult = 74;

/// The version the declarations were written for: 2.03, patch free (spec/audio/fmod-runtime.md V1). FMOD itself refuses a
/// create call whose major or minor differs.
pub const HEADER_VERSION: c_uint = 0x0002_0300;

/// The oldest library accepted: the pinned install's 2.03.09. A later 2.03 patch is accepted too.
pub const MINIMUM_LIBRARY_VERSION: c_uint = 0x0002_0309;

/// Output type: let FMOD pick the platform's device (play).
pub const OUTPUT_AUTODETECT: c_int = 0;
/// Output type: no device, real-time pace (spec/audio/fmod-runtime.md S1).
pub const OUTPUT_NOSOUND: c_int = 2;
/// Output type: no device, as fast as updates are called (spec/audio/fmod-runtime.md S1).
pub const OUTPUT_NOSOUND_NON_REAL_TIME: c_int = 4;

/// Studio stop mode: let the event fade out.
pub const STOP_ALLOW_FADE_OUT: c_int = 0;
/// Studio stop mode: cut the event off.
pub const STOP_IMMEDIATE: c_int = 1;

/// Studio playback state: stopped (the others are playing 0, sustaining 1, starting 3, stopping 4).
pub const PLAYBACK_STOPPED: c_int = 2;

/// Core sound mode flags for loose files (public FMOD_MODE values, as exercised in tools/audio/fmod_smoke.py).
pub const MODE_LOOP_OFF: c_uint = 0x1;
/// Loop forever.
pub const MODE_LOOP_NORMAL: c_uint = 0x2;
/// Flat (not positional).
pub const MODE_2D: c_uint = 0x8;
/// Stream from the file instead of loading it whole.
pub const MODE_CREATE_STREAM: c_uint = 0x80;

/// Studio bank load from memory, "point" mode: FMOD uses the buffer in place, with no copy, and the buffer must stay valid and unchanged until the
/// bank is unloaded (public FMOD_STUDIO_LOAD_MEMORY_MODE value).
pub const LOAD_BANK_MEMORY_POINT: c_int = 1;

/// Studio bank load flags: none (the normal load).
pub const LOAD_BANK_NORMAL: c_uint = 0;

/// Time unit: milliseconds.
pub const TIME_UNIT_MS: c_uint = 1;

/// A handle to an FMOD object of kind `T`. FMOD owns the object; we only hold its address.
///
/// The address is never dereferenced by Rust. It is handed back to FMOD, which looks it up. The raw pointer inside makes
/// the type neither `Send` nor `Sync`: handles stay on the audio thread.
pub struct Handle<T> {
	address: NonNull<T>,
}

impl<T> Handle<T> {
	/// The handle for an address FMOD gave back; none when it gave null.
	pub fn from_address(address: *mut T) -> Option<Handle<T>> {
		NonNull::new(address).map(|address| Handle {
			address,
		})
	}

	/// The address to hand back to FMOD.
	pub fn address(self) -> *mut T {
		self.address.as_ptr()
	}
}

impl<T> Clone for Handle<T> {
	fn clone(&self) -> Handle<T> {
		*self
	}
}

impl<T> Copy for Handle<T> {}

impl<T> PartialEq for Handle<T> {
	fn eq(
		&self,
		other: &Handle<T>,
	) -> bool {
		self.address == other.address
	}
}

impl<T> Eq for Handle<T> {}

impl<T> std::fmt::Debug for Handle<T> {
	fn fmt(
		&self,
		formatter: &mut std::fmt::Formatter<'_>,
	) -> std::fmt::Result {
		write!(formatter, "Handle({:p})", self.address)
	}
}

macro_rules! object_kinds {
	($($(#[$meta:meta])* $kind:ident),* $(,)?) => {
		$(
			$(#[$meta])*
			#[repr(C)]
			pub struct $kind {
				_private: [u8; 0],
			}
		)*
	};
}

object_kinds! {
	/// The core system (mixer, sounds, channels).
	CoreSystem,
	/// The Studio system (banks, events, parameters, mix).
	StudioSystem,
	/// A loaded bank.
	Bank,
	/// What an event is: its facts and a way to make instances.
	EventDescription,
	/// One playing (or about to play) event.
	EventInstance,
	/// A bus of the mix.
	Bus,
	/// A user-volume handle of the mix.
	Vca,
	/// A loaded or streamed loose sound.
	Sound,
	/// One playing loose sound.
	Channel,
	/// A group of channels with one volume.
	ChannelGroup,
	/// A positional reverb zone.
	Reverb3d,
	/// A connection between two parts of the mixer (returned, not used).
	DspConnection,
	/// The structure FMOD fills in for a keyed sound; opaque to us.
	SoundInfo,
	/// Extra information for creating a sound; always passed as null by us.
	CreateSoundExInfo,
}

/// Three numbers, in the documented layout.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Vector {
	/// East-west.
	pub x: f32,
	/// North-south.
	pub y: f32,
	/// Level.
	pub z: f32,
}

/// Position, velocity and orientation of an event or a listener.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Attributes3d {
	/// Where.
	pub position: Vector,
	/// How fast.
	pub velocity: Vector,
	/// Facing.
	pub forward: Vector,
	/// Up.
	pub up: Vector,
}

/// A 128-bit identifier.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Guid {
	/// First 32 bits.
	pub data1: c_uint,
	/// Next 16 bits.
	pub data2: u16,
	/// Next 16 bits.
	pub data3: u16,
	/// Last 64 bits.
	pub data4: [u8; 8],
}

/// Identifies a parameter inside an event or among the shared ones.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ParameterId {
	/// First half.
	pub data1: c_uint,
	/// Second half.
	pub data2: c_uint,
}

/// What a parameter is. The layout is confirmed by sane names and ranges for all events (spec/audio/fmod-runtime.md).
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ParameterDescription {
	/// Name, owned by FMOD, valid while the bank is loaded.
	pub name: *const c_char,
	/// Its identifier.
	pub id: ParameterId,
	/// Lowest value.
	pub minimum: f32,
	/// Highest value.
	pub maximum: f32,
	/// Value before anyone sets it.
	pub default_value: f32,
	/// Kind (0 game controlled, 1 distance ...).
	pub kind: c_int,
	/// Flag bits (1 read only, 2 automatic, 4 global, 8 discrete, 16 labeled).
	pub flags: c_uint,
	/// Its GUID.
	pub guid: Guid,
}

impl ParameterDescription {
	/// An all-zero description, for FMOD to fill in.
	pub fn empty() -> ParameterDescription {
		ParameterDescription {
			name: std::ptr::null(),
			id: ParameterId::default(),
			minimum: 0.0,
			maximum: 0.0,
			default_value: 0.0,
			kind: 0,
			flags: 0,
			guid: Guid::default(),
		}
	}
}

/// The 12 numbers of a reverb preset, in the documented order.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ReverbProperties {
	/// Decay time in milliseconds.
	pub decay_time: f32,
	/// Early reflection delay in milliseconds.
	pub early_delay: f32,
	/// Late reverb delay in milliseconds.
	pub late_delay: f32,
	/// Reference frequency of the high-frequency decay, in hertz.
	pub hf_reference: f32,
	/// High-frequency decay ratio, percent.
	pub hf_decay_ratio: f32,
	/// Diffusion, percent.
	pub diffusion: f32,
	/// Density, percent.
	pub density: f32,
	/// Low shelf frequency, hertz.
	pub low_shelf_frequency: f32,
	/// Low shelf gain, decibels.
	pub low_shelf_gain: f32,
	/// High cut frequency, hertz.
	pub high_cut: f32,
	/// Early and late mix, percent.
	pub early_late_mix: f32,
	/// Wet level, decibels.
	pub wet_level: f32,
}

/// Studio's optional tuning, set before initialisation.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct AdvancedSettings {
	/// Size of this struct in bytes, as the documentation requires.
	pub size: c_int,
	/// Size of the command queue in bytes.
	pub command_queue_size: c_uint,
	/// Initial size of the handle table.
	pub handle_initial_size: c_uint,
	/// Update period in milliseconds.
	pub studio_update_period: c_int,
	/// Size of the idle sample data pool in bytes.
	pub idle_sample_data_pool_size: c_int,
	/// Delay before streaming data is scheduled, in milliseconds.
	pub streaming_schedule_delay: c_uint,
	/// Key for encrypted banks; null for none.
	pub encryption_key: *const c_char,
}

/// A designer-written property of an event.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct UserProperty {
	/// Name.
	pub name: *const c_char,
	/// Which kind of value (int, bool, float, string).
	pub kind: c_int,
	/// The value, in the eight bytes the documented union takes.
	pub value: u64,
}

/// Called when a channel changes state (arguments in the documented order: channel control, control type, callback type,
/// two data pointers). We pass none.
pub type ChannelControlCallback = Option<
	unsafe extern "C" fn(*mut c_void, c_int, c_uint, *mut c_void, *mut c_void) -> FmodResult,
>;
/// Called for Studio system events (system, event type, command data, user data). We pass none.
pub type StudioSystemCallback =
	Option<unsafe extern "C" fn(*mut StudioSystem, c_uint, *mut c_void, *mut c_void) -> FmodResult>;
/// Called for event instance events (event type, instance, parameters). We pass none.
pub type EventCallback =
	Option<unsafe extern "C" fn(c_uint, *mut EventInstance, *mut c_void) -> FmodResult>;

#[cfg(test)]
mod tests {
	use super::*;
	use std::mem::size_of;

	#[test]
	fn struct_sizes_match_the_documented_layouts() {
		assert_eq!(size_of::<Vector>(), 12);
		assert_eq!(size_of::<Attributes3d>(), 48);
		assert_eq!(size_of::<Guid>(), 16);
		assert_eq!(size_of::<ParameterId>(), 8);
		assert_eq!(size_of::<ReverbProperties>(), 48);
		#[cfg(target_pointer_width = "64")]
		{
			assert_eq!(size_of::<ParameterDescription>(), 56);
			assert_eq!(size_of::<UserProperty>(), 24);
		}
	}

	#[test]
	fn a_null_address_is_no_handle() {
		assert!(Handle::<Bank>::from_address(std::ptr::null_mut()).is_none());
		let handle = Handle::<Bank>::from_address(8 as *mut Bank).unwrap();
		assert_eq!(handle.address() as usize, 8);
	}
}
