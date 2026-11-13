//! The identity of the pinned build's runtime (spec/ui/video.md VD2, VD3a): its size and its SHA-256.

use pz_core::hash::sha256_hex;

/// The size of the pinned build's `libBink2x64.so`.
pub const PINNED_SIZE_BYTES: usize = 262_400;
/// The SHA-256 of the pinned build's `libBink2x64.so`.
pub const PINNED_SHA256: &str = "0b737b80c816fd820de2bee1cf23938818b182bd7d9b1c437445d7e91fc8fe9c";

/// Whether a file is the one the calls were measured on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LibraryIdentity {
	/// The pinned build's file.
	Pinned,
	/// Another file: it is tried, but a disagreement with a video's own header turns video off for the run.
	Unknown,
}

/// The identity of the library whose bytes are given.
pub fn identify(bytes: &[u8]) -> LibraryIdentity {
	if bytes.len() == PINNED_SIZE_BYTES && sha256_hex(bytes) == PINNED_SHA256 {
		LibraryIdentity::Pinned
	} else {
		LibraryIdentity::Unknown
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn other_bytes_are_unknown() {
		assert_eq!(identify(b"not the library"), LibraryIdentity::Unknown);
		assert_eq!(identify(&[0u8; PINNED_SIZE_BYTES]), LibraryIdentity::Unknown);
	}
}
