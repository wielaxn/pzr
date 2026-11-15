//! The only module of the crate that calls into the FMOD libraries, and so the only one with `unsafe`.
//!
//! Everything outside this module sees safe methods on [`Sys`]. Why the calls are sound, once, for the whole module:
//!
//! 1. **The function pointers are real.** [`FunctionTable`] holds pointers looked up by name in the libraries it keeps
//!    open, with signatures written from FMOD's public API reference (checked by `tools/audio/fmod_smoke.py`).
//! 2. **Pointers we pass are valid for the call.** Every pointer argument points at a local variable, a buffer or a
//!    `CString` that lives past the call. FMOD copies the strings we pass (paths, names) during the call; the one string it
//!    may keep, the file name of a streamed sound, is owned by [`raw::Stream`] until the sound is released.
//! 3. **Handles come from FMOD.** A handle is an address FMOD gave us, wrapped in [`Handle`]. Studio handles are looked up
//!    inside FMOD on every call, so a released one makes the call fail with an error instead of crashing. Core handles
//!    (sounds, channels, groups) are released only by the code that created them, once.
//! 4. **One thread.** [`Sys`] holds raw handles, so it is neither `Send` nor `Sync`: it is built and used on the audio thread
//!    only (FMOD's Studio and core systems are driven from one thread here).

/// Calls one FMOD function from a table and turns its answer into a `Result`.
///
/// The call goes through [`FunctionTable::invoke`], the one place a function pointer is called, which also writes the call to the trace
/// when there is one. The arguments are given as written for a direct call; `invoke` takes them as one tuple.
macro_rules! fmod_call {
	($table:expr, $function:ident ( $($argument:expr),* $(,)? )) => {{
		let result = $table.invoke(stringify!($function), $table.$function, ($($argument,)*));
		$crate::backend::fmod::sys::check(stringify!($function), result)
	}};
}

mod mapped_file;
mod marker_callback;
mod raw;
mod studio;
mod table;
pub mod trace;
pub mod types;

use std::ffi::{CStr, CString, c_int, c_uint};
use std::path::Path;

use libloading::Library;

pub use marker_callback::{TimelineMarker, take_markers};
pub use raw::Stream;
pub use studio::InstanceState;
pub use table::{FunctionTable, LoadError};
pub use types::*;

use crate::logic::sound_backend::FmodOutput;

/// A call into FMOD that did not answer success.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FmodError {
	/// The function that failed, as named in the table.
	pub function: &'static str,
	/// What it answered; [`CODE_OURS_TEXT_TOO_LONG`] when the failure was ours.
	pub code: i32,
}

impl std::fmt::Display for FmodError {
	fn fmt(
		&self,
		formatter: &mut std::fmt::Formatter<'_>,
	) -> std::fmt::Result {
		write!(formatter, "{} failed with FMOD result {}", self.function, self.code)
	}
}

impl std::error::Error for FmodError {}

/// The code of a failure that is ours: a text FMOD returned did not fit our buffer.
pub const CODE_OURS_TEXT_TOO_LONG: i32 = -2;

/// The code of a failure that is ours: a name or path held a zero byte and cannot be a C string.
pub const CODE_OURS_BAD_TEXT: i32 = -3;

/// The code of a failure that is ours: FMOD answered success but handed back a null handle.
pub const CODE_OURS_NULL_HANDLE: i32 = -4;

/// Turns FMOD's answer into a `Result`.
pub(super) fn check(
	function: &'static str,
	result: FmodResult,
) -> Result<(), FmodError> {
	if result == RESULT_OK {
		return Ok(());
	}
	Err(FmodError {
		function,
		code: result,
	})
}

/// The library version a system reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LibraryVersion {
	/// Packed `0x00MMmmpp` (major, minor, patch in hexadecimal digits, as FMOD packs it).
	pub packed: c_uint,
	/// The build number.
	pub build: c_uint,
}

impl LibraryVersion {
	/// The version as `major.minor.patch` with two-digit minor and patch, such as `2.03.09`.
	pub fn text(self) -> String {
		format!(
			"{:x}.{:02x}.{:02x}",
			self.packed >> 16,
			(self.packed >> 8) & 0xFF,
			self.packed & 0xFF
		)
	}

	/// Accepts the pinned line (same major and minor as the declarations) at the pinned patch or later.
	pub fn is_supported(self) -> bool {
		let same_line = self.packed >> 8 == HEADER_VERSION >> 8;
		same_line && self.packed >= MINIMUM_LIBRARY_VERSION
	}
}

/// Why the libraries could not be started.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpenError {
	/// A library or a function in it was missing.
	Load(LoadError),
	/// A call failed while starting.
	Call(FmodError),
	/// The libraries are not the line the declarations were written for.
	UnsupportedVersion(String),
	/// The output that is active is not the one asked for. Checked after start so that a no-sound request can never end up on
	/// a real device.
	OutputNotHonoured {
		/// The output type asked for.
		asked: c_int,
		/// The output type FMOD reports.
		active: c_int,
	},
}

impl std::fmt::Display for OpenError {
	fn fmt(
		&self,
		formatter: &mut std::fmt::Formatter<'_>,
	) -> std::fmt::Result {
		match self {
			OpenError::Load(error) => write!(formatter, "{}", error.message),
			OpenError::Call(error) => write!(formatter, "{error}"),
			OpenError::OutputNotHonoured {
				asked,
				active,
			} => write!(formatter, "FMOD runs output type {active} although {asked} was asked for"),
			OpenError::UnsupportedVersion(version) => write!(
				formatter,
				"FMOD {version} is not supported (this build speaks 2.03, patch 09 or later)"
			),
		}
	}
}

impl From<FmodError> for OpenError {
	fn from(error: FmodError) -> OpenError {
		OpenError::Call(error)
	}
}

/// The core file names of the libraries inside the natives folder of an install (verified on Linux x86-64 only).
pub const CORE_LIBRARY_FILE: &str = "libfmod.so";
/// The Studio file name; Studio needs the core library already loaded.
pub const STUDIO_LIBRARY_FILE: &str = "libfmodstudio.so";

/// Opens the two libraries, core first and visible to the dynamic linker so Studio finds it by its soname, then looks up
/// every function.
pub fn load_libraries(natives_dir: &Path) -> Result<FunctionTable, LoadError> {
	let core = open_library(&natives_dir.join(CORE_LIBRARY_FILE))?;
	let studio = open_library(&natives_dir.join(STUDIO_LIBRARY_FILE))?;
	FunctionTable::resolve_all(core, studio)
}

#[cfg(unix)]
fn open_library(path: &Path) -> Result<Library, LoadError> {
	use libloading::os::unix::{Library as UnixLibrary, RTLD_GLOBAL, RTLD_NOW};
	// SAFETY: opening a library runs its initialisers. These are the user's own installed FMOD libraries, the same files the
	// game loads; nothing else is run.
	let library = unsafe { UnixLibrary::open(Some(path), RTLD_NOW | RTLD_GLOBAL) };
	library.map(Library::from).map_err(|error| LoadError {
		message: format!("cannot open {}: {error}", path.display()),
	})
}

#[cfg(not(unix))]
fn open_library(path: &Path) -> Result<Library, LoadError> {
	// SAFETY: as for the Unix version. Window and macOS file names are still to verify (docs/design/audio.md, section 5).
	unsafe { Library::new(path) }.map_err(|error| LoadError {
		message: format!("cannot open {}: {error}", path.display()),
	})
}

/// How many mixer channels the Studio system is started with (spec/audio/ui.md UA1, measured on the stock).
const MAX_CHANNELS: c_int = 1024;

/// The core initialisation flags the stock passes to the Studio initialise call: the raw number of the measured call (spec/audio/ui.md UA1).
const CORE_INIT_FLAGS: c_uint = 0x20300;

/// The software mixer's sample rate (spec/audio/ui.md UA1).
const SAMPLE_RATE: c_int = 32000;

/// The software mixer's speaker mode: the raw number of the measured call (spec/audio/ui.md UA1), 5.1 in FMOD's list.
const SPEAKER_MODE: c_int = 6;

/// How many raw speakers the software format declares: none (spec/audio/ui.md UA1).
const RAW_SPEAKERS: c_int = 0;

/// The distance factor, doppler scale and rolloff scale the stock sets (spec/audio/ui.md UA1: "set the 3D settings (1, 1, 1)").
const THREE_D_SCALE: f32 = 1.0;

/// A started FMOD Studio system and the core system under it.
pub struct Sys {
	table: FunctionTable,
	studio: Handle<StudioSystem>,
	core: Handle<CoreSystem>,
	version: LibraryVersion,
	/// The bank files FMOD points its sample data into; they stay mapped until the Studio system is released.
	mapped_banks: Vec<mapped_file::MappedFile>,
}

impl Sys {
	/// Starts FMOD with the given output in the order the stock does (spec/audio/ui.md UA1): creates the Studio system, takes its core
	/// system, reads and checks the version, sets the software format and the output on the core system, initialises, sets the 3D settings.
	/// With a no-sound output no device is opened.
	pub fn open(
		table: FunctionTable,
		output: FmodOutput,
	) -> Result<Sys, OpenError> {
		let (studio, core) = create_studio(&table)?;
		let mut sys = Sys {
			table,
			studio,
			core,
			version: LibraryVersion {
				packed: 0,
				build: 0,
			},
			mapped_banks: Vec::new(),
		};
		match read_version(&sys.table, core) {
			Ok(version) => sys.version = version,
			Err(error) => {
				sys.shutdown();
				return Err(error.into());
			}
		}
		if !sys.version.is_supported() {
			let text = sys.version.text();
			sys.shutdown();
			return Err(OpenError::UnsupportedVersion(text));
		}
		if let Err(error) = sys.start(output) {
			sys.shutdown();
			return Err(error);
		}
		Ok(sys)
	}

	fn start(
		&mut self,
		output: FmodOutput,
	) -> Result<(), OpenError> {
		let output_type = match output {
			FmodOutput::NoSound => OUTPUT_NOSOUND,
			FmodOutput::NoSoundNonRealTime => OUTPUT_NOSOUND_NON_REAL_TIME,
			FmodOutput::Device => OUTPUT_AUTODETECT,
		};
		let core = self.core.address();
		let studio = self.studio.address();
		// pzr:dev D230 the stock also sets the core advanced settings, one bypassed unit on the master group and three reverb slots, whose contents its trace does not show; ours sends none
		fmod_call!(
			self.table,
			system_set_software_format(core, SAMPLE_RATE, SPEAKER_MODE, RAW_SPEAKERS)
		)?;
		// The stock never sets an output: the platform's own is the default. A no-sound request is ours and is set before the system starts.
		if output != FmodOutput::Device {
			fmod_call!(self.table, system_set_output(core, output_type))?;
		}
		fmod_call!(
			self.table,
			studio_system_initialize(
				studio,
				MAX_CHANNELS,
				0,
				CORE_INIT_FLAGS,
				std::ptr::null_mut()
			)
		)?;
		fmod_call!(
			self.table,
			system_set_3d_settings(core, THREE_D_SCALE, THREE_D_SCALE, THREE_D_SCALE)
		)?;
		let active = self.active_output()?;
		// A device request may be resolved by FMOD to a concrete type; a no-sound request must be honoured exactly, so it can
		// never end up on a real device.
		if output != FmodOutput::Device && active != output_type {
			return Err(OpenError::OutputNotHonoured {
				asked: output_type,
				active,
			});
		}
		if let Some(tracer) = self.table.tracer() {
			tracer.info_output(
				output_name(active),
				active,
				&self.version.text(),
				self.version.build,
			);
		}
		Ok(())
	}

	/// The version the libraries reported at start.
	pub fn version(&self) -> LibraryVersion {
		self.version
	}

	/// Which output type is active, as FMOD reports it.
	pub fn active_output(&self) -> Result<c_int, FmodError> {
		let mut output: c_int = 0;
		fmod_call!(self.table, system_get_output(self.core.address(), &mut output))?;
		Ok(output)
	}

	/// Writes a scenario step into the trace, when there is one.
	pub fn trace_mark(
		&self,
		name: &str,
		unix_ms: u64,
		game_frame: u64,
	) {
		if let Some(tracer) = self.table.tracer() {
			tracer.mark(name, unix_ms, game_frame);
		}
	}

	/// Shuts the Studio system down, which also releases the core system under it.
	pub fn shutdown(mut self) {
		let studio = self.studio.address();
		let result =
			self.table.invoke("studio_system_release", self.table.studio_system_release, (studio,));
		// A failing release has nothing left to clean up, so the answer is dropped on purpose.
		let _ = result;
		for mapping in std::mem::take(&mut self.mapped_banks) {
			mapping.unmap();
		}
		if let Some(tracer) = self.table.tracer() {
			tracer.finish();
		}
	}
}

/// The name of an output type in the trace.
fn output_name(output: c_int) -> &'static str {
	match output {
		OUTPUT_NOSOUND => "NOSOUND",
		OUTPUT_NOSOUND_NON_REAL_TIME => "NOSOUND_NRT",
		_ => "DEVICE",
	}
}

/// Reads the library version from the core system.
fn read_version(
	table: &FunctionTable,
	core: Handle<CoreSystem>,
) -> Result<LibraryVersion, FmodError> {
	let (mut packed, mut build): (c_uint, c_uint) = (0, 0);
	fmod_call!(table, system_get_version(core.address(), &mut packed, &mut build))?;
	Ok(LibraryVersion {
		packed,
		build,
	})
}

fn create_studio(
	table: &FunctionTable
) -> Result<(Handle<StudioSystem>, Handle<CoreSystem>), FmodError> {
	let mut studio: *mut StudioSystem = std::ptr::null_mut();
	let mut core: *mut CoreSystem = std::ptr::null_mut();
	fmod_call!(table, studio_system_create(&mut studio, HEADER_VERSION))?;
	fmod_call!(table, studio_system_get_core_system(studio, &mut core))?;
	let studio = handle_from("studio_system_create", studio)?;
	let core = handle_from("studio_system_get_core_system", core)?;
	Ok((studio, core))
}

/// The handle in an address FMOD filled; an error when it is null.
pub(super) fn handle_from<T>(
	function: &'static str,
	address: *mut T,
) -> Result<Handle<T>, FmodError> {
	Handle::from_address(address).ok_or(FmodError {
		function,
		code: CODE_OURS_NULL_HANDLE,
	})
}

/// A path as the C string FMOD wants; none when it holds a zero byte.
pub(super) fn c_text(text: &str) -> Option<CString> {
	CString::new(text).ok()
}

/// The text in a zero-terminated buffer FMOD filled.
pub(super) fn text_in(buffer: &[u8]) -> String {
	let end = buffer.iter().position(|byte| *byte == 0).unwrap_or(buffer.len());
	String::from_utf8_lossy(&buffer[..end]).into_owned()
}

/// A NUL-terminated name from FMOD, owned by FMOD, read at once.
///
/// # Safety
/// `pointer` must be null or point at a NUL-terminated string that stays valid for the call.
pub(super) unsafe fn text_at(pointer: *const std::ffi::c_char) -> String {
	if pointer.is_null() {
		return String::new();
	}
	// SAFETY: the caller promises a valid NUL-terminated string.
	unsafe { CStr::from_ptr(pointer) }.to_string_lossy().into_owned()
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn versions_of_the_pinned_line_at_the_pinned_patch_or_later_are_supported() {
		let version = |packed| LibraryVersion {
			packed,
			build: 0,
		};
		assert!(version(0x0002_0309).is_supported());
		assert!(version(0x0002_030A).is_supported());
		assert!(!version(0x0002_0308).is_supported());
		assert!(!version(0x0002_0200).is_supported());
		assert!(!version(0x0002_0400).is_supported());
		assert!(!version(0x0003_0300).is_supported());
		assert_eq!(version(0x0002_0309).text(), "2.03.09");
	}

	#[test]
	fn text_stops_at_the_first_zero_byte() {
		assert_eq!(text_in(b"event:/UI/Click\0garbage"), "event:/UI/Click");
		assert_eq!(text_in(b"no terminator"), "no terminator");
	}
}
