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
/// This is the one place a function pointer is called. SAFETY, as the module comment says: the table's pointers are real
/// and typed from the API reference; every pointer argument the callers build points at a live local, buffer or `CString`;
/// handles are FMOD's own; and the thread is the audio thread.
macro_rules! fmod_call {
	($table:expr, $function:ident ( $($argument:expr),* $(,)? )) => {{
		// SAFETY: see the module comment of `fmod::sys` and the comment on this macro.
		let result = unsafe { ($table.$function)($($argument),*) };
		$crate::backend::fmod::sys::check(stringify!($function), result)
	}};
}

mod raw;
mod studio;
mod table;
pub mod types;

use std::ffi::{CStr, CString, c_int, c_uint};
use std::path::Path;

use libloading::Library;

pub use raw::Stream;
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

/// How many mixer channels the Studio system is started with. The value the smoke test ran with
/// (tools/audio/fmod_smoke.py); tuning under a zombie horde is an open question of the design.
const MAX_CHANNELS: c_int = 256;

/// A started FMOD Studio system and the core system under it.
pub struct Sys {
	table: FunctionTable,
	studio: Handle<StudioSystem>,
	core: Handle<CoreSystem>,
	version: LibraryVersion,
}

impl Sys {
	/// Starts FMOD with the given output: checks the version, creates the Studio system, sets the output on its core system
	/// before initialising, then initialises. With a no-sound output no device is opened.
	pub fn open(
		table: FunctionTable,
		output: FmodOutput,
	) -> Result<Sys, OpenError> {
		let version = probe_version(&table)?;
		if !version.is_supported() {
			return Err(OpenError::UnsupportedVersion(version.text()));
		}
		let studio = create_studio(&table)?;
		let mut sys = Sys {
			table,
			studio: studio.0,
			core: studio.1,
			version,
		};
		sys.start(output)?;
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
		fmod_call!(self.table, system_set_output(core, output_type))?;
		fmod_call!(
			self.table,
			studio_system_initialize(studio, MAX_CHANNELS, 0, 0, std::ptr::null_mut())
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

	/// Shuts the Studio system down, which also releases the core system under it.
	pub fn shutdown(self) {
		let studio = self.studio.address();
		// SAFETY: see the module comment; `self` is consumed, so the handle is not used again. A failing release has nothing
		// left to clean up, so the answer is dropped on purpose.
		let _ = unsafe { (self.table.studio_system_release)(studio) };
	}
}

/// Creates a core system only to read the library version, then releases it.
fn probe_version(table: &FunctionTable) -> Result<LibraryVersion, FmodError> {
	let mut system: *mut CoreSystem = std::ptr::null_mut();
	let (mut packed, mut build): (c_uint, c_uint) = (0, 0);
	fmod_call!(table, system_create(&mut system, HEADER_VERSION))?;
	let result = fmod_call!(table, system_get_version(system, &mut packed, &mut build));
	let released = fmod_call!(table, system_release(system));
	result?;
	released?;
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
