//! A file mapped read-only into memory, for a sound bank FMOD points its sample data into.
//!
//! The pages belong to the file, not to the program's heap: the system reads one in when a sound plays and may drop it again when it is
//! short of memory. FMOD Studio's other way to load a bank file copies every sample the program asks for into the heap (380 MB for the
//! pinned banks, docs/performance/memory.md).

use std::ffi::c_void;
use std::path::Path;

/// A read-only mapping of a whole file. It is unmapped only by [`MappedFile::unmap`]: FMOD keeps reading it for as long as the bank is
/// loaded, so a mapping whose owner is dropped by accident stays mapped (a leak) rather than turning into a stale address.
pub struct MappedFile {
	address: *mut c_void,
	length: usize,
}

// SAFETY: the mapping is read-only and nothing else holds its address; FMOD reads it on its own threads while the audio thread keeps
// the mapping alive, so moving the owner between threads moves no shared mutable state.
unsafe impl Send for MappedFile {}

impl MappedFile {
	/// Where the mapping starts, as the buffer FMOD is given.
	pub fn address(&self) -> *mut c_void {
		self.address
	}

	/// The file's size in bytes.
	pub fn length(&self) -> usize {
		self.length
	}
}

#[cfg(unix)]
impl MappedFile {
	/// Maps the file at `path`; an error when it cannot be opened or is empty.
	pub fn open(path: &Path) -> std::io::Result<MappedFile> {
		use std::os::fd::AsRawFd;
		let file = std::fs::File::open(path)?;
		let length = usize::try_from(file.metadata()?.len())
			.map_err(|_| std::io::Error::other("the file is larger than the address space"))?;
		if length == 0 {
			return Err(std::io::Error::other("the file is empty"));
		}
		// SAFETY: a fresh read-only private mapping of a file we hold open (the mapping outlives the descriptor); the arguments are the
		// documented ones and the result is checked against MAP_FAILED before it is used.
		let address = unsafe {
			libc::mmap(
				std::ptr::null_mut(),
				length,
				libc::PROT_READ,
				libc::MAP_PRIVATE,
				file.as_raw_fd(),
				0,
			)
		};
		if address == libc::MAP_FAILED {
			return Err(std::io::Error::last_os_error());
		}
		Ok(MappedFile {
			address,
			length,
		})
	}
}

#[cfg(not(unix))]
impl MappedFile {
	/// Mapping is only built for Unix systems; the bank is loaded from its file there instead.
	pub fn open(_path: &Path) -> std::io::Result<MappedFile> {
		Err(std::io::Error::from(std::io::ErrorKind::Unsupported))
	}
}

#[cfg(unix)]
impl MappedFile {
	/// Unmaps the file. Call it only after FMOD has released every bank that points into it.
	pub fn unmap(self) {
		// SAFETY: the address and length are those of the mapping `open` made; `self` is consumed, so it is unmapped once.
		unsafe {
			libc::munmap(self.address, self.length);
		}
	}
}

#[cfg(not(unix))]
impl MappedFile {
	/// Nothing is ever mapped here.
	pub fn unmap(self) {}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_mapped_file_shows_the_bytes_of_the_file() {
		let path = std::env::temp_dir().join(format!("pz_audio_mapped_{}.bin", std::process::id()));
		std::fs::write(&path, b"FSB5 sample data").unwrap();
		let mapped = MappedFile::open(&path);
		std::fs::remove_file(&path).ok();
		let mapped = mapped.expect("an ordinary file maps");
		assert_eq!(mapped.length(), 16);
		// SAFETY: the mapping is 16 bytes long and alive.
		let bytes = unsafe { std::slice::from_raw_parts(mapped.address().cast::<u8>(), 16) };
		assert_eq!(bytes, b"FSB5 sample data");
		mapped.unmap();
	}

	#[test]
	fn a_missing_file_does_not_map() {
		assert!(MappedFile::open(Path::new("/nonexistent/pz-audio/none.bank")).is_err());
	}
}
