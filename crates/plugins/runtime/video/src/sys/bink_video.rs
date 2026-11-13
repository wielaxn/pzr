use std::ffi::{CString, c_void};
use std::path::Path;
use std::ptr::NonNull;
use std::sync::Arc;

use super::block_info::BlockInfo;
use super::raw_functions::{Handle, LoadError, RawFunctions};

/// The open flag that says the track list set before is the one to use (spec/ui/video.md VD4 step 2); with no track the clip's audio is not played.
const OPEN_FLAG_SOUND_TRACK: u32 = 0x0000_4000;
/// The surface value that writes red, green, blue, alpha in memory order with alpha 255 (measured, "black-box measurements" BB5).
const SURFACE_RGBA: u32 = 4;
/// The seek flags that decode the frames before the target, so the picture is right (measured, BB15; flag 1 gives a wrong picture).
const SEEK_EXACT: i32 = 0;
const BYTES_PER_PIXEL: usize = 4;
const FIELD_COUNT: usize = 7;

/// The library, opened and ready to open videos. Cheap to clone: the clones share the one open library.
#[derive(Clone)]
pub struct BinkLibrary {
	functions: Arc<RawFunctions>,
}

impl BinkLibrary {
	/// Opens the library at `path`, looks the functions up and tells it that no sound track is wanted. A sound system is never registered, so no
	/// audio device is opened (spec/ui/video.md VD9).
	pub fn load(path: &Path) -> Result<BinkLibrary, LoadError> {
		let functions = RawFunctions::open_library(path)?;
		// SAFETY: the documented call with no tracks and a null list, made once before the first open.
		unsafe { (functions.set_sound_track)(0, std::ptr::null_mut()) };
		Ok(BinkLibrary {
			functions: Arc::new(functions),
		})
	}

	/// Opens a video file; none when the library refuses it.
	pub fn open(
		&self,
		path: &Path,
	) -> Option<BinkVideo> {
		let name = CString::new(path.to_str()?).ok()?;
		// SAFETY: `name` is a C string that lives past the call.
		let handle = unsafe { (self.functions.open)(name.as_ptr(), OPEN_FLAG_SOUND_TRACK) };
		Some(BinkVideo {
			functions: self.functions.clone(),
			handle: NonNull::new(handle)?,
		})
	}
}

/// One open video. The handle is closed when this is dropped. It holds a raw address, so it is not `Send`: the worker thread that opened it uses it
/// and closes it (spec/ui/video.md VD10).
pub struct BinkVideo {
	functions: Arc<RawFunctions>,
	handle: NonNull<c_void>,
}

impl BinkVideo {
	fn raw(&self) -> Handle {
		self.handle.as_ptr()
	}

	/// The information block's first seven fields.
	pub fn info(&self) -> BlockInfo {
		let block = self.raw().cast::<u32>();
		let mut fields = [0u32; FIELD_COUNT];
		for (index, field) in fields.iter_mut().enumerate() {
			// SAFETY: the block an open handle points to starts with seven `u32` fields (spec/ui/video.md VD4 step 3, measured on this library); the
			// handle stays open while `self` lives.
			*field = unsafe { block.add(index).read() };
		}
		BlockInfo {
			width: fields[0],
			height: fields[1],
			frame_count: fields[2],
			frame: fields[3],
			last_decoded: fields[4],
			rate_numerator: fields[5],
			rate_denominator: fields[6],
		}
	}

	/// Decodes the frame to be shown.
	pub fn decode(&mut self) {
		// SAFETY: the handle is open. Every answer measured was 0 (BB9), so the result carries nothing we use.
		unsafe { (self.functions.do_frame)(self.raw()) };
	}

	/// Makes the next frame the one to be shown; after the last frame it is frame 1 again (BB13).
	pub fn next_frame(&mut self) {
		// SAFETY: the handle is open.
		unsafe { (self.functions.next_frame)(self.raw()) };
	}

	/// Moves to `frame`, counted from 1, decoding what the picture needs.
	pub fn seek(
		&mut self,
		frame: u32,
	) {
		// SAFETY: the handle is open; a frame out of range is clamped by the library (BB14).
		unsafe { (self.functions.goto)(self.raw(), frame, SEEK_EXACT) };
	}

	/// Copies the decoded frame into `buffer` as red, green, blue, alpha with the top row first, `width * 4` bytes a row. The whole frame is always
	/// written: the destination height does not limit it (BB10), so the buffer must hold it all, which is checked here.
	pub fn copy_rgba(
		&mut self,
		buffer: &mut [u8],
	) -> bool {
		let info = self.info();
		let pitch = info.width as usize * BYTES_PER_PIXEL;
		if buffer.len() < pitch * info.height as usize {
			return false;
		}
		// SAFETY: the buffer holds `height` rows of `pitch` bytes (checked above), the pitch is positive (a negative one crashes the library,
		// BB11) and the library writes exactly that many bytes from the start of the buffer (BB10).
		let result = unsafe {
			(self.functions.copy_to_buffer)(
				self.raw(),
				buffer.as_mut_ptr().cast(),
				pitch as i32,
				info.height,
				0,
				0,
				SURFACE_RGBA,
			)
		};
		result == 0
	}
}

impl Drop for BinkVideo {
	fn drop(&mut self) {
		// SAFETY: closes the handle once; it is not used again.
		unsafe { (self.functions.close)(self.raw()) };
	}
}
