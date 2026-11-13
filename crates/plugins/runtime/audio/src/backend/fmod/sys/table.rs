//! The function table: every FMOD function the spec lists (spec/audio/fmod-api-subset.tsv, 159 functions: 58 core, 101
//! Studio), declared once with our own signatures and looked up by name in the user's installed libraries.
//!
//! One macro writes the struct, the lookup by name and a stand-in table for tests from the same list, so the three can
//! never disagree. A name in the list is the symbol without its `FMOD_` prefix; core functions are also tried with the
//! `FMOD5_` prefix (spec/audio/fmod-runtime.md L1).

use std::ffi::{c_char, c_int, c_uint, c_void};

use libloading::Library;

use super::trace::{FmodFn, Tracer};
use super::types::*;

/// A symbol the libraries do not export, or a library that would not open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadError {
	/// What went wrong, naming the symbol or the file.
	pub message: String,
}

const CORE_PREFIXES: &[&str] = &["FMOD_", "FMOD5_"];
const STUDIO_PREFIXES: &[&str] = &["FMOD_"];

/// Looks up one function by trying each prefix in turn.
fn resolve<T: Copy>(
	library: &Library,
	prefixes: &[&str],
	name: &str,
) -> Result<T, LoadError> {
	for prefix in prefixes {
		let symbol = format!("{prefix}{name}\0");
		// SAFETY: `T` is the exact function-pointer type declared for this name in the macro list below, taken from FMOD's
		// public API reference. The library stays open as long as the table holds it (see `FunctionTable::_libraries`), so
		// the copied pointer never outlives the code it points to. A missing symbol is an `Err`, not a null pointer.
		if let Ok(found) = unsafe { library.get::<T>(symbol.as_bytes()) } {
			return Ok(*found);
		}
	}
	Err(LoadError {
		message: format!("the FMOD library has no function named {}{name}", prefixes[0]),
	})
}

macro_rules! function_table {
	(
		core { $( $core_field:ident = $core_name:literal : fn($($core_arg:ty),* $(,)?); )* }
		studio { $( $studio_field:ident = $studio_name:literal : fn($($studio_arg:ty),* $(,)?); )* }
	) => {
		/// Every FMOD function the client uses, resolved. Each field is a plain C function pointer; calling one is `unsafe`
		/// and only the safe wrappers of this module do it.
		pub struct FunctionTable {
			$( pub $core_field: unsafe extern "C" fn($($core_arg),*) -> FmodResult, )*
			$( pub $studio_field: unsafe extern "C" fn($($studio_arg),*) -> FmodResult, )*
			/// Where calls are traced, when a program asked for a trace.
			tracer: Option<Tracer>,
			/// The open libraries; they must outlive every pointer above, so they are kept here and dropped last.
			_libraries: Option<(Library, Library)>,
		}

		impl FunctionTable {
			/// The full symbol name of every function in the table, in declaration order.
			pub const SYMBOLS: &'static [&'static str] = &[
				$( concat!("FMOD_", $core_name), )*
				$( concat!("FMOD_", $studio_name), )*
			];

			/// The public C name of the function a field holds (`studio_event_instance_start` is `FMOD_Studio_EventInstance_Start`), for a trace.
			pub fn public_name(field: &str) -> &'static str {
				match field {
					$( stringify!($core_field) => concat!("FMOD_", $core_name), )*
					$( stringify!($studio_field) => concat!("FMOD_", $studio_name), )*
					_ => "FMOD_unknown",
				}
			}

			/// Looks every function up. The first missing one is the error.
			pub fn resolve_all(core: Library, studio: Library) -> Result<FunctionTable, LoadError> {
				Ok(FunctionTable {
					$( $core_field: resolve(&core, CORE_PREFIXES, $core_name)?, )*
					$( $studio_field: resolve(&studio, STUDIO_PREFIXES, $studio_name)?, )*
					tracer: None,
					_libraries: Some((core, studio)),
				})
			}

			/// A table whose every function answers "not supported" and does nothing, for tests to override field by field.
			#[cfg(test)]
			pub fn unsupported() -> FunctionTable {
				FunctionTable {
					$( $core_field: {
						unsafe extern "C" fn stand_in($(_: $core_arg),*) -> FmodResult { RESULT_UNSUPPORTED_BY_TEST_TABLE }
						stand_in
					}, )*
					$( $studio_field: {
						unsafe extern "C" fn stand_in($(_: $studio_arg),*) -> FmodResult { RESULT_UNSUPPORTED_BY_TEST_TABLE }
						stand_in
					}, )*
					tracer: None,
					_libraries: None,
				}
			}
		}
	};
}

impl FunctionTable {
	/// Traces every call made through the table from now on.
	pub fn attach_tracer(
		&mut self,
		tracer: Tracer,
	) {
		self.tracer = Some(tracer);
	}

	/// The tracer, when one is attached.
	pub fn tracer(&self) -> Option<&Tracer> {
		self.tracer.as_ref()
	}

	/// Calls one function of the table, and writes the call to the trace when there is one. The arguments are one tuple so each fits its
	/// parameter's type, as for a direct call.
	///
	/// SAFETY (of the call inside): the module comment of `fmod::sys`: the table's pointers are real and typed from the API reference, every
	/// pointer argument the callers build points at a live local, buffer or `CString`, handles are FMOD's own, and the thread is the audio thread.
	pub(super) fn invoke<F: FmodFn>(
		&self,
		field: &'static str,
		function: F,
		args: F::Args,
	) -> FmodResult {
		let Some(tracer) = &self.tracer else {
			// SAFETY: see above.
			return unsafe { function.call(&args) };
		};
		let start = tracer.begin();
		// SAFETY: see above.
		let result = unsafe { function.call(&args) };
		tracer.record(
			FunctionTable::public_name(field),
			start,
			result,
			&F::inputs(&args),
			&F::outputs(&args),
		);
		result
	}
}

/// What the test table's stand-ins answer. Not an FMOD result code; tests only.
#[cfg(test)]
pub const RESULT_UNSUPPORTED_BY_TEST_TABLE: FmodResult = -1000;

type Cs = *mut CoreSystem;
type Ss = *mut StudioSystem;
type Text = *const c_char;
type Buffer = *mut c_char;

function_table! {
	core {
		system_create = "System_Create": fn(*mut Cs, c_uint);
		system_release = "System_Release": fn(Cs);
		system_set_output = "System_SetOutput": fn(Cs, c_int);
		system_get_output = "System_GetOutput": fn(Cs, *mut c_int);
		system_get_version = "System_GetVersion": fn(Cs, *mut c_uint, *mut c_uint);
		system_set_software_format = "System_SetSoftwareFormat": fn(Cs, c_int, c_int, c_int);
		system_set_software_channels = "System_SetSoftwareChannels": fn(Cs, c_int);
		system_set_dsp_buffer_size = "System_SetDSPBufferSize": fn(Cs, c_uint, c_int);
		system_init = "System_Init": fn(Cs, c_int, c_uint, *mut c_void);
		system_close = "System_Close": fn(Cs);
		system_update = "System_Update": fn(Cs);
		system_get_num_drivers = "System_GetNumDrivers": fn(Cs, *mut c_int);
		system_get_driver_info = "System_GetDriverInfo": fn(Cs, c_int, Buffer, c_int, *mut Guid, *mut c_int, *mut c_int, *mut c_int);
		system_set_driver = "System_SetDriver": fn(Cs, c_int);
		system_set_3d_settings = "System_Set3DSettings": fn(Cs, f32, f32, f32);
		system_set_3d_num_listeners = "System_Set3DNumListeners": fn(Cs, c_int);
		system_set_3d_listener_attributes = "System_Set3DListenerAttributes": fn(Cs, c_int, *const Vector, *const Vector, *const Vector, *const Vector);
		system_create_sound = "System_CreateSound": fn(Cs, Text, c_uint, *mut CreateSoundExInfo, *mut *mut Sound);
		system_create_stream = "System_CreateStream": fn(Cs, Text, c_uint, *mut CreateSoundExInfo, *mut *mut Sound);
		system_play_sound = "System_PlaySound": fn(Cs, *mut Sound, *mut ChannelGroup, FmodBool, *mut *mut Channel);
		system_create_channel_group = "System_CreateChannelGroup": fn(Cs, Text, *mut *mut ChannelGroup);
		system_get_master_channel_group = "System_GetMasterChannelGroup": fn(Cs, *mut *mut ChannelGroup);
		system_create_reverb_3d = "System_CreateReverb3D": fn(Cs, *mut *mut Reverb3d);
		system_set_reverb_properties = "System_SetReverbProperties": fn(Cs, c_int, *const ReverbProperties);
		sound_release = "Sound_Release": fn(*mut Sound);
		sound_get_length = "Sound_GetLength": fn(*mut Sound, *mut c_uint, c_uint);
		sound_get_format = "Sound_GetFormat": fn(*mut Sound, *mut c_int, *mut c_int, *mut c_int, *mut c_int);
		sound_set_mode = "Sound_SetMode": fn(*mut Sound, c_uint);
		sound_set_loop_count = "Sound_SetLoopCount": fn(*mut Sound, c_int);
		sound_set_3d_min_max_distance = "Sound_Set3DMinMaxDistance": fn(*mut Sound, f32, f32);
		channel_stop = "Channel_Stop": fn(*mut Channel);
		channel_is_playing = "Channel_IsPlaying": fn(*mut Channel, *mut FmodBool);
		channel_set_paused = "Channel_SetPaused": fn(*mut Channel, FmodBool);
		channel_get_paused = "Channel_GetPaused": fn(*mut Channel, *mut FmodBool);
		channel_set_volume = "Channel_SetVolume": fn(*mut Channel, f32);
		channel_get_volume = "Channel_GetVolume": fn(*mut Channel, *mut f32);
		channel_set_pitch = "Channel_SetPitch": fn(*mut Channel, f32);
		channel_set_position = "Channel_SetPosition": fn(*mut Channel, c_uint, c_uint);
		channel_get_position = "Channel_GetPosition": fn(*mut Channel, *mut c_uint, c_uint);
		channel_set_loop_count = "Channel_SetLoopCount": fn(*mut Channel, c_int);
		channel_set_mode = "Channel_SetMode": fn(*mut Channel, c_uint);
		channel_set_3d_attributes = "Channel_Set3DAttributes": fn(*mut Channel, *const Vector, *const Vector);
		channel_set_3d_min_max_distance = "Channel_Set3DMinMaxDistance": fn(*mut Channel, f32, f32);
		channel_set_channel_group = "Channel_SetChannelGroup": fn(*mut Channel, *mut ChannelGroup);
		channel_set_callback = "Channel_SetCallback": fn(*mut Channel, ChannelControlCallback);
		channel_set_mute = "Channel_SetMute": fn(*mut Channel, FmodBool);
		channel_group_release = "ChannelGroup_Release": fn(*mut ChannelGroup);
		channel_group_set_volume = "ChannelGroup_SetVolume": fn(*mut ChannelGroup, f32);
		channel_group_get_volume = "ChannelGroup_GetVolume": fn(*mut ChannelGroup, *mut f32);
		channel_group_set_paused = "ChannelGroup_SetPaused": fn(*mut ChannelGroup, FmodBool);
		channel_group_set_mute = "ChannelGroup_SetMute": fn(*mut ChannelGroup, FmodBool);
		channel_group_stop = "ChannelGroup_Stop": fn(*mut ChannelGroup);
		channel_group_add_group = "ChannelGroup_AddGroup": fn(*mut ChannelGroup, *mut ChannelGroup, FmodBool, *mut *mut DspConnection);
		channel_group_set_pitch = "ChannelGroup_SetPitch": fn(*mut ChannelGroup, f32);
		reverb_3d_set_properties = "Reverb3D_SetProperties": fn(*mut Reverb3d, *const ReverbProperties);
		reverb_3d_set_3d_attributes = "Reverb3D_Set3DAttributes": fn(*mut Reverb3d, *const Vector, f32, f32);
		reverb_3d_set_active = "Reverb3D_SetActive": fn(*mut Reverb3d, FmodBool);
		reverb_3d_release = "Reverb3D_Release": fn(*mut Reverb3d);
	}
	studio {
		studio_system_create = "Studio_System_Create": fn(*mut Ss, c_uint);
		studio_system_get_core_system = "Studio_System_GetCoreSystem": fn(Ss, *mut Cs);
		studio_system_initialize = "Studio_System_Initialize": fn(Ss, c_int, c_uint, c_uint, *mut c_void);
		studio_system_release = "Studio_System_Release": fn(Ss);
		studio_system_update = "Studio_System_Update": fn(Ss);
		studio_system_flush_commands = "Studio_System_FlushCommands": fn(Ss);
		studio_system_flush_sample_loading = "Studio_System_FlushSampleLoading": fn(Ss);
		studio_system_load_bank_file = "Studio_System_LoadBankFile": fn(Ss, Text, c_uint, *mut *mut Bank);
		studio_system_load_bank_memory = "Studio_System_LoadBankMemory": fn(Ss, *const c_char, c_int, c_int, c_uint, *mut *mut Bank);
		studio_system_unload_all = "Studio_System_UnloadAll": fn(Ss);
		studio_system_get_bank_count = "Studio_System_GetBankCount": fn(Ss, *mut c_int);
		studio_system_get_bank_list = "Studio_System_GetBankList": fn(Ss, *mut *mut Bank, c_int, *mut c_int);
		studio_system_get_event = "Studio_System_GetEvent": fn(Ss, Text, *mut *mut EventDescription);
		studio_system_get_event_by_id = "Studio_System_GetEventByID": fn(Ss, *const Guid, *mut *mut EventDescription);
		studio_system_get_bus = "Studio_System_GetBus": fn(Ss, Text, *mut *mut Bus);
		studio_system_get_vca = "Studio_System_GetVCA": fn(Ss, Text, *mut *mut Vca);
		studio_system_lookup_id = "Studio_System_LookupID": fn(Ss, Text, *mut Guid);
		studio_system_lookup_path = "Studio_System_LookupPath": fn(Ss, *const Guid, Buffer, c_int, *mut c_int);
		studio_system_set_num_listeners = "Studio_System_SetNumListeners": fn(Ss, c_int);
		studio_system_set_listener_attributes = "Studio_System_SetListenerAttributes": fn(Ss, c_int, *const Attributes3d, *const Vector);
		studio_system_set_listener_weight = "Studio_System_SetListenerWeight": fn(Ss, c_int, f32);
		studio_system_set_parameter_by_name = "Studio_System_SetParameterByName": fn(Ss, Text, f32, FmodBool);
		studio_system_set_parameter_by_id = "Studio_System_SetParameterByID": fn(Ss, ParameterId, f32, FmodBool);
		studio_system_set_parameter_by_name_with_label = "Studio_System_SetParameterByNameWithLabel": fn(Ss, Text, Text, FmodBool);
		studio_system_get_parameter_by_name = "Studio_System_GetParameterByName": fn(Ss, Text, *mut f32, *mut f32);
		studio_system_set_parameters_by_ids = "Studio_System_SetParametersByIDs": fn(Ss, *const ParameterId, *mut f32, c_int, FmodBool);
		studio_system_get_parameter_description_count = "Studio_System_GetParameterDescriptionCount": fn(Ss, *mut c_int);
		studio_system_get_parameter_description_list = "Studio_System_GetParameterDescriptionList": fn(Ss, *mut ParameterDescription, c_int, *mut c_int);
		studio_system_get_parameter_description_by_name = "Studio_System_GetParameterDescriptionByName": fn(Ss, Text, *mut ParameterDescription);
		studio_system_get_sound_info = "Studio_System_GetSoundInfo": fn(Ss, Text, *mut SoundInfo);
		studio_system_set_advanced_settings = "Studio_System_SetAdvancedSettings": fn(Ss, *mut AdvancedSettings);
		studio_system_set_callback = "Studio_System_SetCallback": fn(Ss, StudioSystemCallback, c_uint);
		bank_unload = "Studio_Bank_Unload": fn(*mut Bank);
		bank_get_path = "Studio_Bank_GetPath": fn(*mut Bank, Buffer, c_int, *mut c_int);
		bank_get_loading_state = "Studio_Bank_GetLoadingState": fn(*mut Bank, *mut c_int);
		bank_load_sample_data = "Studio_Bank_LoadSampleData": fn(*mut Bank);
		bank_unload_sample_data = "Studio_Bank_UnloadSampleData": fn(*mut Bank);
		bank_get_event_count = "Studio_Bank_GetEventCount": fn(*mut Bank, *mut c_int);
		bank_get_event_list = "Studio_Bank_GetEventList": fn(*mut Bank, *mut *mut EventDescription, c_int, *mut c_int);
		bank_get_bus_count = "Studio_Bank_GetBusCount": fn(*mut Bank, *mut c_int);
		bank_get_bus_list = "Studio_Bank_GetBusList": fn(*mut Bank, *mut *mut Bus, c_int, *mut c_int);
		bank_get_vca_count = "Studio_Bank_GetVCACount": fn(*mut Bank, *mut c_int);
		bank_get_vca_list = "Studio_Bank_GetVCAList": fn(*mut Bank, *mut *mut Vca, c_int, *mut c_int);
		bank_get_string_count = "Studio_Bank_GetStringCount": fn(*mut Bank, *mut c_int);
		bank_get_string_info = "Studio_Bank_GetStringInfo": fn(*mut Bank, c_int, *mut Guid, Buffer, c_int, *mut c_int);
		event_description_create_instance = "Studio_EventDescription_CreateInstance": fn(*mut EventDescription, *mut *mut EventInstance);
		event_description_get_path = "Studio_EventDescription_GetPath": fn(*mut EventDescription, Buffer, c_int, *mut c_int);
		event_description_get_id = "Studio_EventDescription_GetID": fn(*mut EventDescription, *mut Guid);
		event_description_get_length = "Studio_EventDescription_GetLength": fn(*mut EventDescription, *mut c_int);
		event_description_is_3d = "Studio_EventDescription_Is3D": fn(*mut EventDescription, *mut FmodBool);
		event_description_is_oneshot = "Studio_EventDescription_IsOneshot": fn(*mut EventDescription, *mut FmodBool);
		event_description_is_snapshot = "Studio_EventDescription_IsSnapshot": fn(*mut EventDescription, *mut FmodBool);
		event_description_is_stream = "Studio_EventDescription_IsStream": fn(*mut EventDescription, *mut FmodBool);
		event_description_has_sustain_point = "Studio_EventDescription_HasSustainPoint": fn(*mut EventDescription, *mut FmodBool);
		event_description_get_min_max_distance = "Studio_EventDescription_GetMinMaxDistance": fn(*mut EventDescription, *mut f32, *mut f32);
		event_description_get_parameter_description_count = "Studio_EventDescription_GetParameterDescriptionCount": fn(*mut EventDescription, *mut c_int);
		event_description_get_parameter_description_by_index = "Studio_EventDescription_GetParameterDescriptionByIndex": fn(*mut EventDescription, c_int, *mut ParameterDescription);
		event_description_get_parameter_description_by_name = "Studio_EventDescription_GetParameterDescriptionByName": fn(*mut EventDescription, Text, *mut ParameterDescription);
		event_description_get_instance_count = "Studio_EventDescription_GetInstanceCount": fn(*mut EventDescription, *mut c_int);
		event_description_release_all_instances = "Studio_EventDescription_ReleaseAllInstances": fn(*mut EventDescription);
		event_description_load_sample_data = "Studio_EventDescription_LoadSampleData": fn(*mut EventDescription);
		event_description_unload_sample_data = "Studio_EventDescription_UnloadSampleData": fn(*mut EventDescription);
		event_description_get_user_property_count = "Studio_EventDescription_GetUserPropertyCount": fn(*mut EventDescription, *mut c_int);
		event_description_get_user_property_by_index = "Studio_EventDescription_GetUserPropertyByIndex": fn(*mut EventDescription, c_int, *mut UserProperty);
		event_instance_start = "Studio_EventInstance_Start": fn(*mut EventInstance);
		event_instance_stop = "Studio_EventInstance_Stop": fn(*mut EventInstance, c_int);
		event_instance_release = "Studio_EventInstance_Release": fn(*mut EventInstance);
		event_instance_is_valid = "Studio_EventInstance_IsValid": fn(*mut EventInstance);
		event_instance_get_playback_state = "Studio_EventInstance_GetPlaybackState": fn(*mut EventInstance, *mut c_int);
		event_instance_set_paused = "Studio_EventInstance_SetPaused": fn(*mut EventInstance, FmodBool);
		event_instance_get_paused = "Studio_EventInstance_GetPaused": fn(*mut EventInstance, *mut FmodBool);
		event_instance_set_3d_attributes = "Studio_EventInstance_Set3DAttributes": fn(*mut EventInstance, *const Attributes3d);
		event_instance_get_3d_attributes = "Studio_EventInstance_Get3DAttributes": fn(*mut EventInstance, *mut Attributes3d);
		event_instance_set_parameter_by_name = "Studio_EventInstance_SetParameterByName": fn(*mut EventInstance, Text, f32, FmodBool);
		event_instance_set_parameter_by_name_with_label = "Studio_EventInstance_SetParameterByNameWithLabel": fn(*mut EventInstance, Text, Text, FmodBool);
		event_instance_set_parameter_by_id = "Studio_EventInstance_SetParameterByID": fn(*mut EventInstance, ParameterId, f32, FmodBool);
		event_instance_set_parameters_by_ids = "Studio_EventInstance_SetParametersByIDs": fn(*mut EventInstance, *const ParameterId, *mut f32, c_int, FmodBool);
		event_instance_get_parameter_by_name = "Studio_EventInstance_GetParameterByName": fn(*mut EventInstance, Text, *mut f32, *mut f32);
		event_instance_set_volume = "Studio_EventInstance_SetVolume": fn(*mut EventInstance, f32);
		event_instance_get_volume = "Studio_EventInstance_GetVolume": fn(*mut EventInstance, *mut f32, *mut f32);
		event_instance_set_pitch = "Studio_EventInstance_SetPitch": fn(*mut EventInstance, f32);
		event_instance_set_timeline_position = "Studio_EventInstance_SetTimelinePosition": fn(*mut EventInstance, c_int);
		event_instance_get_timeline_position = "Studio_EventInstance_GetTimelinePosition": fn(*mut EventInstance, *mut c_int);
		event_instance_key_off = "Studio_EventInstance_KeyOff": fn(*mut EventInstance);
		event_instance_is_virtual = "Studio_EventInstance_IsVirtual": fn(*mut EventInstance, *mut FmodBool);
		event_instance_set_property = "Studio_EventInstance_SetProperty": fn(*mut EventInstance, c_int, f32);
		event_instance_set_listener_mask = "Studio_EventInstance_SetListenerMask": fn(*mut EventInstance, c_uint);
		event_instance_set_reverb_level = "Studio_EventInstance_SetReverbLevel": fn(*mut EventInstance, c_int, f32);
		event_instance_set_callback = "Studio_EventInstance_SetCallback": fn(*mut EventInstance, EventCallback, c_uint);
		event_instance_get_channel_group = "Studio_EventInstance_GetChannelGroup": fn(*mut EventInstance, *mut *mut ChannelGroup);
		event_instance_get_description = "Studio_EventInstance_GetDescription": fn(*mut EventInstance, *mut *mut EventDescription);
		bus_set_volume = "Studio_Bus_SetVolume": fn(*mut Bus, f32);
		bus_get_volume = "Studio_Bus_GetVolume": fn(*mut Bus, *mut f32, *mut f32);
		bus_set_mute = "Studio_Bus_SetMute": fn(*mut Bus, FmodBool);
		bus_set_paused = "Studio_Bus_SetPaused": fn(*mut Bus, FmodBool);
		bus_stop_all_events = "Studio_Bus_StopAllEvents": fn(*mut Bus, c_int);
		bus_get_path = "Studio_Bus_GetPath": fn(*mut Bus, Buffer, c_int, *mut c_int);
		bus_lock_channel_group = "Studio_Bus_LockChannelGroup": fn(*mut Bus);
		bus_get_channel_group = "Studio_Bus_GetChannelGroup": fn(*mut Bus, *mut *mut ChannelGroup);
		vca_set_volume = "Studio_VCA_SetVolume": fn(*mut Vca, f32);
		vca_get_volume = "Studio_VCA_GetVolume": fn(*mut Vca, *mut f32, *mut f32);
		vca_get_path = "Studio_VCA_GetPath": fn(*mut Vca, Buffer, c_int, *mut c_int);
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use std::collections::BTreeSet;
	use std::path::Path;

	/// The call list the spec writer measured: spec/audio/fmod-api-subset.tsv, symbol column.
	fn spec_symbols() -> BTreeSet<String> {
		let path = Path::new(env!("CARGO_MANIFEST_DIR"))
			.join("../../../../spec/audio/fmod-api-subset.tsv");
		let text = std::fs::read_to_string(path).expect("the spec table is part of the repository");
		text.lines().skip(1).filter_map(|line| line.split('\t').nth(2)).map(str::to_owned).collect()
	}

	/// Functions the stock's call trace shows (spec/audio/ui.md UA4, UA5) that the spec's list of 159 does not hold yet
	/// (spec/QUESTIONS.md audio.ui.boot.002).
	const MEASURED_EXTRAS: [&str; 1] = ["FMOD_Studio_System_SetParameterByID"];

	#[test]
	fn the_table_declares_the_159_functions_of_the_spec_and_the_measured_extras() {
		let declared: BTreeSet<String> =
			FunctionTable::SYMBOLS.iter().map(|s| (*s).to_owned()).collect();
		assert_eq!(FunctionTable::SYMBOLS.len(), 159 + MEASURED_EXTRAS.len());
		assert_eq!(declared.len(), FunctionTable::SYMBOLS.len(), "no function is declared twice");
		let mut expected = spec_symbols();
		expected.extend(MEASURED_EXTRAS.iter().map(|s| (*s).to_owned()));
		assert_eq!(declared, expected);
	}

	#[test]
	fn the_stand_in_table_answers_every_call_with_the_test_result() {
		let table = FunctionTable::unsupported();
		let mut system: *mut StudioSystem = std::ptr::null_mut();
		// SAFETY: the stand-in ignores its arguments.
		let result = unsafe { (table.studio_system_create)(&mut system, HEADER_VERSION) };
		assert_eq!(result, RESULT_UNSUPPORTED_BY_TEST_TABLE);
	}
}
