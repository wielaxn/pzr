//! The seven functions of the Bink interface a picture-only player calls (spec/ui/video.md VD4), looked up by name.

use std::ffi::{c_char, c_void};
use std::path::Path;

use libloading::Library;

/// The address `BinkOpen` gives for an open video.
pub type Handle = *mut c_void;

/// The library would not open, or lacks a function of the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadError {
	/// What went wrong, naming the file or the function.
	pub message: String,
}

impl std::fmt::Display for LoadError {
	fn fmt(
		&self,
		formatter: &mut std::fmt::Formatter<'_>,
	) -> std::fmt::Result {
		formatter.write_str(&self.message)
	}
}

impl std::error::Error for LoadError {}

/// Every function the player uses, resolved. Calling one is `unsafe`; the safe wrappers of this module are the only callers.
pub struct RawFunctions {
	/// `BinkSetSoundTrack(total_tracks, tracks)`.
	pub set_sound_track: unsafe extern "C" fn(u32, *mut u32),
	/// `BinkOpen(name, flags)`: the handle, null on failure.
	pub open: unsafe extern "C" fn(*const c_char, u32) -> Handle,
	/// `BinkDoFrame(handle)`.
	pub do_frame: unsafe extern "C" fn(Handle) -> i32,
	/// `BinkCopyToBuffer(handle, dest, pitch, dest_height, dest_x, dest_y, flags)`.
	pub copy_to_buffer: unsafe extern "C" fn(Handle, *mut c_void, i32, u32, u32, u32, u32) -> i32,
	/// `BinkNextFrame(handle)`.
	pub next_frame: unsafe extern "C" fn(Handle),
	/// `BinkGoto(handle, frame, flags)`.
	pub goto: unsafe extern "C" fn(Handle, u32, i32),
	/// `BinkClose(handle)`.
	pub close: unsafe extern "C" fn(Handle),
	/// The open library; it must outlive every pointer above, so it is kept here and dropped last.
	_library: Library,
}

fn resolve<T: Copy>(
	library: &Library,
	name: &str,
) -> Result<T, LoadError> {
	let symbol = format!("{name}\0");
	// SAFETY: `T` is the function-pointer type declared for this name in `RawFunctions`, taken from the public Bink documents. The library
	// stays open as long as the table holds it (`_library`), so the copied pointer never outlives the code it points to. A missing symbol is
	// an `Err`, not a null pointer.
	unsafe { library.get::<T>(symbol.as_bytes()) }.map(|found| *found).map_err(|_| LoadError {
		message: format!("the Bink library has no function named {name}"),
	})
}

impl RawFunctions {
	/// Opens the library at `path` and looks the seven functions up. The first missing one is the error.
	pub fn open_library(path: &Path) -> Result<RawFunctions, LoadError> {
		// SAFETY: loading a shared library runs its initialisers; this is the user's own installed runtime, loaded by the same means as
		// the FMOD libraries (docs/design/audio.md section 3).
		let library = unsafe { Library::new(path) }.map_err(|error| LoadError {
			message: format!("cannot open {}: {error}", path.display()),
		})?;
		Ok(RawFunctions {
			set_sound_track: resolve(&library, "BinkSetSoundTrack")?,
			open: resolve(&library, "BinkOpen")?,
			do_frame: resolve(&library, "BinkDoFrame")?,
			copy_to_buffer: resolve(&library, "BinkCopyToBuffer")?,
			next_frame: resolve(&library, "BinkNextFrame")?,
			goto: resolve(&library, "BinkGoto")?,
			close: resolve(&library, "BinkClose")?,
			_library: library,
		})
	}
}
