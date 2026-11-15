//! A fake function table for tests: plain C functions that record what they are called with and answer from a small made-up
//! sound bank set. No library is opened and no sound can be made.
//!
//! Every `unsafe` block in this file reads or writes through a pointer the code under test passed to the C function, which is
//! valid for the call, or reads a string it built as a C string.
//!
//! The fakes share one global record, so every test that uses them holds [`serial`] for its whole run.

use std::collections::BTreeSet;
use std::ffi::{CStr, c_char, c_int, c_uint, c_void};
use std::sync::{Mutex, MutexGuard, PoisonError};

use super::sys::*;

/// Bank handles: the strings bank (3 strings) and the main bank (3 events, 1 bus, 1 VCA).
const STRINGS_BANK: usize = 0x1000;
const MAIN_BANK: usize = 0x1001;
/// Event descriptions: a one-shot click, a looping 3D ambience with one parameter, and an event with no path.
pub const CLICK_EVENT: usize = 0x2000;
pub const AMBIENCE_EVENT: usize = 0x2001;
const PATHLESS_EVENT: usize = 0x2002;
pub const MUSIC_EVENT_DESCRIPTION: usize = 0x2003;
const FIRST_INSTANCE: usize = 0x3000;
const INFO_BUS: usize = 0x4000;
const MASTER_BUS: usize = 0x4001;
const MUSIC_VCA: usize = 0x5000;
const FIRST_GROUP: usize = 0x6000;
const FIRST_SOUND: usize = 0x7000;
const FIRST_CHANNEL: usize = 0x8000;

/// The version the fake library reports unless a test changes it: 2.03.09.
pub const PINNED_VERSION: c_uint = 0x0002_0309;

pub struct Fake {
	pub calls: Vec<String>,
	pub version: c_uint,
	banks_loaded: usize,
	instances: usize,
	groups: usize,
	sounds: usize,
	pub stopped: BTreeSet<usize>,
	/// The output type last set; what the fake reports as active unless `ignore_output` is set.
	pub output: c_int,
	pub ignore_output: bool,
}

impl Fake {
	const fn new() -> Fake {
		Fake {
			calls: Vec::new(),
			version: PINNED_VERSION,
			banks_loaded: 0,
			instances: 0,
			groups: 0,
			sounds: 0,
			stopped: BTreeSet::new(),
			output: 0,
			ignore_output: false,
		}
	}
}

static FAKE: Mutex<Fake> = Mutex::new(Fake::new());
static SERIAL: Mutex<()> = Mutex::new(());
/// Held by a test to make the fake update block, so the queue behind the audio thread fills.
pub static UPDATE_GATE: Mutex<()> = Mutex::new(());

/// Takes the right to use the fakes, and resets them.
pub fn serial() -> MutexGuard<'static, ()> {
	let guard = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
	*state() = Fake::new();
	guard
}

pub fn state() -> MutexGuard<'static, Fake> {
	FAKE.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn calls() -> Vec<String> {
	state().calls.clone()
}

/// Marks an instance as ended by itself, the way a one-shot does.
pub fn finish_instance(address: usize) {
	state().stopped.insert(address);
}

/// The index of the first recorded call that starts with this text.
pub fn position_of(prefix: &str) -> Option<usize> {
	calls().iter().position(|call| call.starts_with(prefix))
}

pub fn record(text: String) {
	state().calls.push(text);
}

unsafe fn text(pointer: *const c_char) -> String {
	// SAFETY: the callers pass strings the code under test built as C strings.
	unsafe { CStr::from_ptr(pointer) }.to_string_lossy().into_owned()
}

fn address<T>(value: usize) -> *mut T {
	value as *mut T
}

fn write_text(
	value: &str,
	buffer: *mut c_char,
	size: c_int,
	retrieved: *mut c_int,
) {
	let bytes = value.as_bytes();
	let room = usize::try_from(size).unwrap_or(0);
	// SAFETY: the code under test passes a buffer of `size` bytes and a valid place for the count.
	unsafe {
		for (index, byte) in bytes.iter().take(room.saturating_sub(1)).enumerate() {
			*buffer.add(index) = *byte as c_char;
		}
		*buffer.add(bytes.len().min(room.saturating_sub(1))) = 0;
		*retrieved = (bytes.len() + 1) as c_int;
	}
}

fn check_header(header: c_uint) -> c_int {
	if header >> 8 == HEADER_VERSION >> 8 {
		RESULT_OK
	} else {
		RESULT_HEADER_MISMATCH
	}
}

const NOT_FOUND: c_int = RESULT_EVENT_NOT_FOUND;
const FAKE_FAILURE: c_int = 1;

unsafe extern "C" fn core_create(
	out: *mut *mut CoreSystem,
	header: c_uint,
) -> c_int {
	record("core_create".to_owned());
	unsafe { *out = address(0x10) };
	check_header(header)
}

unsafe extern "C" fn core_release(_: *mut CoreSystem) -> c_int {
	record("core_release".to_owned());
	RESULT_OK
}

unsafe extern "C" fn get_version(
	_: *mut CoreSystem,
	version: *mut c_uint,
	build: *mut c_uint,
) -> c_int {
	unsafe {
		*version = state().version;
		*build = 155273;
	}
	RESULT_OK
}

unsafe extern "C" fn studio_create(
	out: *mut *mut StudioSystem,
	header: c_uint,
) -> c_int {
	record("studio_create".to_owned());
	unsafe { *out = address(0x100) };
	check_header(header)
}

unsafe extern "C" fn get_core_system(
	_: *mut StudioSystem,
	out: *mut *mut CoreSystem,
) -> c_int {
	unsafe { *out = address(0x200) };
	RESULT_OK
}

unsafe extern "C" fn set_output(
	_: *mut CoreSystem,
	output: c_int,
) -> c_int {
	record(format!("set_output {output}"));
	state().output = output;
	RESULT_OK
}

unsafe extern "C" fn get_output(
	_: *mut CoreSystem,
	out: *mut c_int,
) -> c_int {
	let fake = state();
	unsafe {
		*out = if fake.ignore_output {
			OUTPUT_AUTODETECT + 1
		} else {
			fake.output
		}
	};
	RESULT_OK
}

unsafe extern "C" fn initialize(
	_: *mut StudioSystem,
	_: c_int,
	_: c_uint,
	_: c_uint,
	_: *mut c_void,
) -> c_int {
	record("initialize".to_owned());
	RESULT_OK
}

unsafe extern "C" fn studio_release(_: *mut StudioSystem) -> c_int {
	record("studio_release".to_owned());
	RESULT_OK
}

unsafe extern "C" fn studio_update(_: *mut StudioSystem) -> c_int {
	let _gate = UPDATE_GATE.lock().unwrap_or_else(PoisonError::into_inner);
	record("update".to_owned());
	RESULT_OK
}

unsafe extern "C" fn flush_commands(_: *mut StudioSystem) -> c_int {
	record("flush_commands".to_owned());
	RESULT_OK
}

unsafe extern "C" fn load_bank_file(
	_: *mut StudioSystem,
	path: *const c_char,
	_: c_uint,
	out: *mut *mut Bank,
) -> c_int {
	let path = unsafe { text(path) };
	record(format!("load_bank {path}"));
	if path.contains("missing") {
		return FAKE_FAILURE;
	}
	let mut fake = state();
	unsafe { *out = address(STRINGS_BANK + fake.banks_loaded) };
	fake.banks_loaded += 1;
	RESULT_OK
}

unsafe extern "C" fn load_bank_memory(
	_: *mut StudioSystem,
	buffer: *mut c_void,
	length: c_int,
	mode: c_int,
	_: c_uint,
	out: *mut *mut Bank,
) -> c_int {
	record(format!("load_bank_memory {length} bytes, mode {mode}"));
	if buffer.is_null() {
		return FAKE_FAILURE;
	}
	let mut fake = state();
	unsafe { *out = address(STRINGS_BANK + fake.banks_loaded) };
	fake.banks_loaded += 1;
	RESULT_OK
}

unsafe extern "C" fn get_bank_count(
	_: *mut StudioSystem,
	out: *mut c_int,
) -> c_int {
	unsafe { *out = state().banks_loaded as c_int };
	RESULT_OK
}

unsafe extern "C" fn get_bank_list(
	_: *mut StudioSystem,
	array: *mut *mut Bank,
	capacity: c_int,
	written: *mut c_int,
) -> c_int {
	let loaded = state().banks_loaded.min(capacity as usize);
	unsafe {
		for index in 0..loaded {
			*array.add(index) = address(STRINGS_BANK + index);
		}
		*written = loaded as c_int;
	}
	RESULT_OK
}

unsafe extern "C" fn bank_string_count(
	bank: *mut Bank,
	out: *mut c_int,
) -> c_int {
	unsafe {
		*out = if bank as usize == STRINGS_BANK {
			3
		} else {
			0
		}
	};
	RESULT_OK
}

fn fill_list<T>(
	owner: usize,
	only_for: usize,
	items: &[usize],
	array: *mut *mut T,
	written: *mut c_int,
) -> c_int {
	let chosen: &[usize] = if owner == only_for {
		items
	} else {
		&[]
	};
	unsafe {
		for (index, item) in chosen.iter().enumerate() {
			*array.add(index) = address(*item);
		}
		*written = chosen.len() as c_int;
	}
	RESULT_OK
}

fn count_for(
	owner: usize,
	only_for: usize,
	count: c_int,
	out: *mut c_int,
) -> c_int {
	unsafe {
		*out = if owner == only_for {
			count
		} else {
			0
		}
	};
	RESULT_OK
}

unsafe extern "C" fn bank_event_count(
	bank: *mut Bank,
	out: *mut c_int,
) -> c_int {
	count_for(bank as usize, MAIN_BANK, 3, out)
}

unsafe extern "C" fn bank_event_list(
	bank: *mut Bank,
	array: *mut *mut EventDescription,
	_: c_int,
	written: *mut c_int,
) -> c_int {
	fill_list(
		bank as usize,
		MAIN_BANK,
		&[CLICK_EVENT, AMBIENCE_EVENT, PATHLESS_EVENT],
		array,
		written,
	)
}

unsafe extern "C" fn bank_bus_count(
	bank: *mut Bank,
	out: *mut c_int,
) -> c_int {
	count_for(bank as usize, MAIN_BANK, 1, out)
}

unsafe extern "C" fn bank_bus_list(
	bank: *mut Bank,
	array: *mut *mut Bus,
	_: c_int,
	written: *mut c_int,
) -> c_int {
	fill_list(bank as usize, MAIN_BANK, &[INFO_BUS], array, written)
}

unsafe extern "C" fn bank_vca_count(
	bank: *mut Bank,
	out: *mut c_int,
) -> c_int {
	count_for(bank as usize, MAIN_BANK, 1, out)
}

unsafe extern "C" fn bank_vca_list(
	bank: *mut Bank,
	array: *mut *mut Vca,
	_: c_int,
	written: *mut c_int,
) -> c_int {
	fill_list(bank as usize, MAIN_BANK, &[MUSIC_VCA], array, written)
}

unsafe extern "C" fn bus_path(
	_: *mut Bus,
	buffer: *mut c_char,
	size: c_int,
	retrieved: *mut c_int,
) -> c_int {
	write_text("bus:/InGame", buffer, size, retrieved);
	RESULT_OK
}

unsafe extern "C" fn vca_path(
	_: *mut Vca,
	buffer: *mut c_char,
	size: c_int,
	retrieved: *mut c_int,
) -> c_int {
	write_text("vca:/Settings_Music", buffer, size, retrieved);
	RESULT_OK
}

unsafe extern "C" fn event_path(
	event: *mut EventDescription,
	buffer: *mut c_char,
	size: c_int,
	retrieved: *mut c_int,
) -> c_int {
	let path = match event as usize {
		CLICK_EVENT => "event:/UI/Click",
		AMBIENCE_EVENT => "event:/World/Ambiance",
		_ => return FAKE_FAILURE,
	};
	write_text(path, buffer, size, retrieved);
	RESULT_OK
}

fn flag_for(
	event: *mut EventDescription,
	yes_for: usize,
	out: *mut c_int,
) -> c_int {
	unsafe { *out = c_int::from(event as usize == yes_for) };
	RESULT_OK
}

unsafe extern "C" fn event_is_3d(
	event: *mut EventDescription,
	out: *mut c_int,
) -> c_int {
	flag_for(event, AMBIENCE_EVENT, out)
}

unsafe extern "C" fn event_is_oneshot(
	event: *mut EventDescription,
	out: *mut c_int,
) -> c_int {
	flag_for(event, CLICK_EVENT, out)
}

unsafe extern "C" fn event_is_false(
	_: *mut EventDescription,
	out: *mut c_int,
) -> c_int {
	unsafe { *out = 0 };
	RESULT_OK
}

unsafe extern "C" fn event_length(
	event: *mut EventDescription,
	out: *mut c_int,
) -> c_int {
	unsafe {
		*out = if event as usize == CLICK_EVENT {
			300
		} else {
			0
		}
	};
	RESULT_OK
}

unsafe extern "C" fn event_distances(
	_: *mut EventDescription,
	low: *mut f32,
	high: *mut f32,
) -> c_int {
	unsafe {
		*low = 1.0;
		*high = 20.0;
	}
	RESULT_OK
}

unsafe extern "C" fn event_parameter_count(
	event: *mut EventDescription,
	out: *mut c_int,
) -> c_int {
	unsafe { *out = c_int::from(event as usize == AMBIENCE_EVENT) };
	RESULT_OK
}

fn describe(
	name: &'static CStr,
	flags: c_uint,
	description: *mut ParameterDescription,
) {
	unsafe {
		*description = ParameterDescription {
			name: name.as_ptr(),
			minimum: 0.0,
			maximum: 1.0,
			default_value: 0.5,
			flags,
			..ParameterDescription::empty()
		};
	}
}

unsafe extern "C" fn event_parameter_by_index(
	_: *mut EventDescription,
	_: c_int,
	description: *mut ParameterDescription,
) -> c_int {
	describe(c"Wind", 0, description);
	RESULT_OK
}

unsafe extern "C" fn global_parameter_count(
	_: *mut StudioSystem,
	out: *mut c_int,
) -> c_int {
	unsafe { *out = 1 };
	RESULT_OK
}

unsafe extern "C" fn global_parameter_list(
	_: *mut StudioSystem,
	array: *mut ParameterDescription,
	_: c_int,
	written: *mut c_int,
) -> c_int {
	describe(c"Season", 4, array);
	unsafe { *written = 1 };
	RESULT_OK
}

unsafe extern "C" fn get_event(
	_: *mut StudioSystem,
	path: *const c_char,
	out: *mut *mut EventDescription,
) -> c_int {
	let found = match unsafe { text(path) }.as_str() {
		"event:/UI/Click" => CLICK_EVENT,
		"event:/World/Ambiance" => AMBIENCE_EVENT,
		"event:/Music/Main" => MUSIC_EVENT_DESCRIPTION,
		_ => return NOT_FOUND,
	};
	unsafe { *out = address(found) };
	RESULT_OK
}

unsafe extern "C" fn get_bus(
	_: *mut StudioSystem,
	path: *const c_char,
	out: *mut *mut Bus,
) -> c_int {
	let found = match unsafe { text(path) }.as_str() {
		"bus:/" => MASTER_BUS,
		"bus:/InGame" => INFO_BUS,
		_ => return NOT_FOUND,
	};
	unsafe { *out = address(found) };
	RESULT_OK
}

unsafe extern "C" fn get_vca(
	_: *mut StudioSystem,
	path: *const c_char,
	out: *mut *mut Vca,
) -> c_int {
	let found = match unsafe { text(path) }.as_str() {
		"vca:/Settings_Music" => MUSIC_VCA,
		"vca:/Settings_Sfx" => MUSIC_VCA + 1,
		"vca:/Settings_Ambience" => MUSIC_VCA + 2,
		"vca:/Settings_VehicleEngines" => MUSIC_VCA + 3,
		_ => return NOT_FOUND,
	};
	unsafe { *out = address(found) };
	RESULT_OK
}

unsafe extern "C" fn create_instance(
	_: *mut EventDescription,
	out: *mut *mut EventInstance,
) -> c_int {
	let mut fake = state();
	fake.instances += 1;
	let created = FIRST_INSTANCE + fake.instances;
	fake.calls.push(format!("create_instance {created:#x}"));
	unsafe { *out = address(created) };
	RESULT_OK
}

unsafe extern "C" fn instance_start(instance: *mut EventInstance) -> c_int {
	record(format!("start {:#x}", instance as usize));
	RESULT_OK
}

unsafe extern "C" fn instance_stop(
	instance: *mut EventInstance,
	mode: c_int,
) -> c_int {
	let mut fake = state();
	fake.calls.push(format!("stop {:#x} {mode}", instance as usize));
	fake.stopped.insert(instance as usize);
	RESULT_OK
}

unsafe extern "C" fn instance_release(instance: *mut EventInstance) -> c_int {
	record(format!("release {:#x}", instance as usize));
	RESULT_OK
}

unsafe extern "C" fn playback_state(
	instance: *mut EventInstance,
	out: *mut c_int,
) -> c_int {
	let ended = state().stopped.contains(&(instance as usize));
	unsafe {
		*out = if ended {
			PLAYBACK_STOPPED
		} else {
			0
		}
	};
	RESULT_OK
}

unsafe extern "C" fn instance_pose(
	instance: *mut EventInstance,
	attributes: *const Attributes3d,
) -> c_int {
	let position = unsafe { (*attributes).position };
	record(format!("pose {:#x} {} {} {}", instance as usize, position.x, position.y, position.z));
	RESULT_OK
}

unsafe extern "C" fn instance_parameter(
	instance: *mut EventInstance,
	name: *const c_char,
	value: f32,
	_: c_int,
) -> c_int {
	let name = unsafe { text(name) };
	record(format!("parameter {:#x} {name} {value}", instance as usize));
	RESULT_OK
}

unsafe extern "C" fn instance_volume(
	instance: *mut EventInstance,
	volume: f32,
) -> c_int {
	record(format!("volume {:#x} {volume}", instance as usize));
	RESULT_OK
}

unsafe extern "C" fn set_listener_count(
	_: *mut StudioSystem,
	count: c_int,
) -> c_int {
	record(format!("listeners {count}"));
	RESULT_OK
}

unsafe extern "C" fn set_listener(
	_: *mut StudioSystem,
	index: c_int,
	attributes: *const Attributes3d,
	_: *const Vector,
) -> c_int {
	let x = unsafe { (*attributes).position.x };
	record(format!("listener {index} {x}"));
	RESULT_OK
}

unsafe extern "C" fn set_global(
	_: *mut StudioSystem,
	name: *const c_char,
	value: f32,
	_: c_int,
) -> c_int {
	let name = unsafe { text(name) };
	record(format!("global {name} {value}"));
	RESULT_OK
}

unsafe extern "C" fn vca_volume(
	vca: *mut Vca,
	volume: f32,
) -> c_int {
	record(format!("vca_volume {} {volume}", vca as usize - MUSIC_VCA));
	RESULT_OK
}

unsafe extern "C" fn bus_volume(
	bus: *mut Bus,
	volume: f32,
) -> c_int {
	record(format!("bus_volume {:#x} {volume}", bus as usize));
	RESULT_OK
}

unsafe extern "C" fn bus_paused(
	bus: *mut Bus,
	paused: c_int,
) -> c_int {
	record(format!("bus_paused {:#x} {paused}", bus as usize));
	RESULT_OK
}

unsafe extern "C" fn create_group(
	_: *mut CoreSystem,
	name: *const c_char,
	out: *mut *mut ChannelGroup,
) -> c_int {
	let name = unsafe { text(name) };
	let mut fake = state();
	fake.groups += 1;
	fake.calls.push(format!("create_group {name}"));
	unsafe { *out = address(FIRST_GROUP + fake.groups) };
	RESULT_OK
}

unsafe extern "C" fn create_stream(
	_: *mut CoreSystem,
	file: *const c_char,
	mode: c_uint,
	_: *mut CreateSoundExInfo,
	out: *mut *mut Sound,
) -> c_int {
	let file = unsafe { text(file) };
	let mut fake = state();
	fake.sounds += 1;
	fake.calls.push(format!("create_stream {file} {mode:#x}"));
	unsafe { *out = address(FIRST_SOUND + fake.sounds) };
	RESULT_OK
}

unsafe extern "C" fn play_sound(
	_: *mut CoreSystem,
	sound: *mut Sound,
	_: *mut ChannelGroup,
	_: c_int,
	out: *mut *mut Channel,
) -> c_int {
	let channel = FIRST_CHANNEL + (sound as usize - FIRST_SOUND);
	record(format!("play_sound {:#x}", sound as usize));
	unsafe { *out = address(channel) };
	RESULT_OK
}

unsafe extern "C" fn channel_is_playing(
	channel: *mut Channel,
	out: *mut c_int,
) -> c_int {
	let ended = state().stopped.contains(&(channel as usize));
	unsafe { *out = c_int::from(!ended) };
	RESULT_OK
}

unsafe extern "C" fn group_volume(
	group: *mut ChannelGroup,
	volume: f32,
) -> c_int {
	record(format!("group_volume {:#x} {volume}", group as usize));
	RESULT_OK
}

unsafe extern "C" fn sound_release(sound: *mut Sound) -> c_int {
	record(format!("sound_release {:#x}", sound as usize));
	RESULT_OK
}

unsafe extern "C" fn set_software_format(
	_: *mut CoreSystem,
	rate: c_int,
	mode: c_int,
	raw: c_int,
) -> c_int {
	record(format!("software_format {rate} {mode} {raw}"));
	RESULT_OK
}

unsafe extern "C" fn set_3d_settings(
	_: *mut CoreSystem,
	distance: f32,
	doppler: f32,
	rolloff: f32,
) -> c_int {
	record(format!("settings_3d {distance} {doppler} {rolloff}"));
	RESULT_OK
}

/// The shared parameters the fake knows by name; a parameter's id is its place in this list.
const KNOWN_GLOBAL_PARAMETERS: [&str; 10] = [
	"Season",
	"MusicActionStyle",
	"MusicIntensity",
	"MusicThreat",
	"MusicState",
	"MusicToggleMute",
	"MusicWakeState",
	"MusicZombiesTargeting",
	"MusicZombiesVisible",
	"WeatherWind",
];

unsafe extern "C" fn global_parameter_by_name(
	_: *mut StudioSystem,
	name: *const c_char,
	description: *mut ParameterDescription,
) -> c_int {
	let name = unsafe { text(name) };
	let Some(index) = KNOWN_GLOBAL_PARAMETERS.iter().position(|known| *known == name) else {
		return NOT_FOUND;
	};
	unsafe {
		*description = ParameterDescription {
			id: ParameterId {
				data1: index as c_uint,
				data2: 7,
			},
			..ParameterDescription::empty()
		};
	}
	RESULT_OK
}

unsafe extern "C" fn set_global_by_id(
	_: *mut StudioSystem,
	id: ParameterId,
	value: f32,
	_: c_int,
) -> c_int {
	let name = KNOWN_GLOBAL_PARAMETERS.get(id.data1 as usize).copied().unwrap_or("?");
	record(format!("global_id {name} {value}"));
	RESULT_OK
}

unsafe extern "C" fn instance_callback(
	instance: *mut EventInstance,
	_: EventCallback,
	mask: c_uint,
) -> c_int {
	record(format!("callback {:#x} {mask}", instance as usize));
	RESULT_OK
}

unsafe extern "C" fn group_paused(
	group: *mut ChannelGroup,
	paused: c_int,
) -> c_int {
	record(format!("group_paused {:#x} {paused}", group as usize));
	RESULT_OK
}

/// A table whose functions record their calls and answer from the made-up banks above; the rest answer "not supported".
pub fn fake_table() -> FunctionTable {
	let mut table = FunctionTable::unsupported();
	table.system_create = core_create;
	table.system_release = core_release;
	table.system_get_version = get_version;
	table.system_set_output = set_output;
	table.system_get_output = get_output;
	table.studio_system_create = studio_create;
	table.studio_system_get_core_system = get_core_system;
	table.studio_system_initialize = initialize;
	table.studio_system_release = studio_release;
	table.studio_system_update = studio_update;
	table.studio_system_flush_commands = flush_commands;
	table.studio_system_load_bank_file = load_bank_file;
	table.studio_system_load_bank_memory = load_bank_memory;
	table.studio_system_get_bank_count = get_bank_count;
	table.studio_system_get_bank_list = get_bank_list;
	table.bank_get_string_count = bank_string_count;
	table.bank_get_event_count = bank_event_count;
	table.bank_get_event_list = bank_event_list;
	table.bank_get_bus_count = bank_bus_count;
	table.bank_get_bus_list = bank_bus_list;
	table.bank_get_vca_count = bank_vca_count;
	table.bank_get_vca_list = bank_vca_list;
	table.bus_get_path = bus_path;
	table.vca_get_path = vca_path;
	table.event_description_get_path = event_path;
	table.event_description_is_3d = event_is_3d;
	table.event_description_is_oneshot = event_is_oneshot;
	table.event_description_is_snapshot = event_is_false;
	table.event_description_is_stream = event_is_false;
	table.event_description_has_sustain_point = event_is_false;
	table.event_description_get_length = event_length;
	table.event_description_get_min_max_distance = event_distances;
	table.event_description_get_parameter_description_count = event_parameter_count;
	table.event_description_get_parameter_description_by_index = event_parameter_by_index;
	table.studio_system_get_parameter_description_count = global_parameter_count;
	table.studio_system_get_parameter_description_list = global_parameter_list;
	table.studio_system_get_event = get_event;
	table.studio_system_get_bus = get_bus;
	table.studio_system_get_vca = get_vca;
	table.event_description_create_instance = create_instance;
	table.event_instance_start = instance_start;
	table.event_instance_stop = instance_stop;
	table.event_instance_release = instance_release;
	table.event_instance_get_playback_state = playback_state;
	table.event_instance_set_3d_attributes = instance_pose;
	table.event_instance_set_parameter_by_name = instance_parameter;
	table.event_instance_set_volume = instance_volume;
	table.studio_system_set_num_listeners = set_listener_count;
	table.studio_system_set_listener_attributes = set_listener;
	table.studio_system_set_parameter_by_name = set_global;
	table.vca_set_volume = vca_volume;
	table.bus_set_volume = bus_volume;
	table.bus_set_paused = bus_paused;
	table.system_create_channel_group = create_group;
	table.system_create_stream = create_stream;
	table.system_play_sound = play_sound;
	table.channel_is_playing = channel_is_playing;
	table.channel_group_set_volume = group_volume;
	table.sound_release = sound_release;
	table.system_set_software_format = set_software_format;
	table.system_set_3d_settings = set_3d_settings;
	table.studio_system_get_parameter_description_by_name = global_parameter_by_name;
	table.studio_system_set_parameter_by_id = set_global_by_id;
	table.event_instance_set_callback = instance_callback;
	table.channel_group_set_paused = group_paused;
	table
}
