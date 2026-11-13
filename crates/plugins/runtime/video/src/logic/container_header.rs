//! The first 44 bytes of a Bink file (spec/ui/video.md VD6): what the player reads itself to size its buffers and to check the library's block.

use std::io::Read;
use std::path::Path;

use crate::types::ClipInfo;

/// How many bytes of the file the header takes.
pub const HEADER_BYTES: usize = 44;
const BINK_1_SIGNATURE: &[u8] = b"BIK";
const BINK_2_SIGNATURE: &[u8] = b"KB2";
const FRAME_COUNT_AT: usize = 8;
const WIDTH_AT: usize = 20;
const HEIGHT_AT: usize = 24;
const RATE_NUMERATOR_AT: usize = 28;
const RATE_DIVISOR_AT: usize = 32;

/// Reads the numbers of the header; none when the bytes are too few or the signature is not Bink 1 or Bink 2.
pub fn parse_container_header(bytes: &[u8]) -> Option<ClipInfo> {
	if bytes.len() < HEADER_BYTES {
		return None;
	}
	if !bytes.starts_with(BINK_1_SIGNATURE) && !bytes.starts_with(BINK_2_SIGNATURE) {
		return None;
	}
	let number = |at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().expect("four bytes"));
	Some(ClipInfo {
		width: number(WIDTH_AT),
		height: number(HEIGHT_AT),
		frame_count: number(FRAME_COUNT_AT),
		rate_numerator: number(RATE_NUMERATOR_AT),
		rate_denominator: number(RATE_DIVISOR_AT),
	})
}

/// Reads the header of a file; none when the file cannot be read or is not a Bink file.
pub fn read_container_header(path: &Path) -> Option<ClipInfo> {
	let mut bytes = [0u8; HEADER_BYTES];
	std::fs::File::open(path).ok()?.read_exact(&mut bytes).ok()?;
	parse_container_header(&bytes)
}

#[cfg(test)]
mod tests {
	use super::*;

	fn header(
		signature: &[u8; 4],
		width: u32,
		height: u32,
		frames: u32,
	) -> Vec<u8> {
		let mut bytes = vec![0u8; HEADER_BYTES];
		bytes[..4].copy_from_slice(signature);
		bytes[FRAME_COUNT_AT..FRAME_COUNT_AT + 4].copy_from_slice(&frames.to_le_bytes());
		bytes[WIDTH_AT..WIDTH_AT + 4].copy_from_slice(&width.to_le_bytes());
		bytes[HEIGHT_AT..HEIGHT_AT + 4].copy_from_slice(&height.to_le_bytes());
		bytes[RATE_NUMERATOR_AT..RATE_NUMERATOR_AT + 4].copy_from_slice(&60u32.to_le_bytes());
		bytes[RATE_DIVISOR_AT..RATE_DIVISOR_AT + 4].copy_from_slice(&1u32.to_le_bytes());
		bytes
	}

	#[test]
	fn a_bink_1_header_gives_its_numbers() {
		let info = parse_container_header(&header(b"BIKi", 1920, 1080, 1800)).unwrap();
		assert_eq!((info.width, info.height, info.frame_count), (1920, 1080, 1800));
		assert_eq!(info.frames_per_second(), 60.0);
	}

	#[test]
	fn a_bink_2_header_is_read_too() {
		assert!(parse_container_header(&header(b"KB2n", 1920, 1080, 432)).is_some());
	}

	#[test]
	fn other_files_and_short_files_are_refused() {
		assert!(parse_container_header(&header(b"RIFF", 1, 1, 1)).is_none());
		assert!(parse_container_header(b"BIKi").is_none());
	}
}
