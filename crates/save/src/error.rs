//! What can go wrong while reading or writing a save file, and where.

use std::fmt;

/// A save-file problem, with the byte offset in the file where the reader noticed it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveError {
	/// Offset from the start of the file (0 for problems found while writing).
	pub offset: usize,
	/// What went wrong.
	pub kind: SaveErrorKind,
}

/// The reasons a save record is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaveErrorKind {
	/// The file ends before the record does.
	UnexpectedEnd {
		/// How many bytes the reader still needed.
		wanted: usize,
	},
	/// A flag word has a bit that no rule of the format lists (spec save.encoding.001, E6).
	UnlistedFlag {
		/// The record the flag word belongs to.
		record: &'static str,
		/// The unlisted bits.
		bits: u64,
	},
	/// A square holds an object class this crate has no layout for.
	UnknownObjectClass(u8),
	/// A moving-object class id (or the dead-body class) in a square's object list, where the
	/// format never has one (spec save.objects.classes.001, O3).
	ClassNotInSquare(u8),
	/// An item's registry id has no item kind in the table given to the reader.
	UnknownItemKind {
		/// The item's registry id.
		registry_id: i16,
	},
	/// The file is not save version 251 (spec save.version.001).
	UnsupportedVersion(i32),
	/// A part of the format that is not specified yet (see `spec/QUESTIONS.md`).
	Unsupported(&'static str),
	/// A value that no valid file holds.
	Invalid(&'static str),
	/// A stored length does not match the bytes found.
	BadLength {
		/// The stored length.
		stored: usize,
		/// The length measured.
		found: usize,
	},
	/// The checksum in the chunk file head does not match its body.
	CrcMismatch {
		/// The value stored in the head.
		stored: u32,
		/// The value computed from the body.
		computed: u32,
	},
	/// A list is too long for its count field.
	TooMany {
		/// The list.
		what: &'static str,
		/// Its length.
		count: usize,
	},
	/// Bytes remain after the record ended.
	TrailingBytes(usize),
}

/// Result type of every codec in this crate.
pub type SaveResult<T> = Result<T, SaveError>;

impl SaveError {
	/// An error at `offset`.
	pub fn at(offset: usize, kind: SaveErrorKind) -> Self {
		Self { offset, kind }
	}

	/// An error found while writing, where there is no input offset.
	pub fn while_writing(kind: SaveErrorKind) -> Self {
		Self { offset: 0, kind }
	}
}

impl fmt::Display for SaveError {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		write!(
			f,
			"save file error at byte {}: {:?}",
			self.offset, self.kind
		)
	}
}

impl std::error::Error for SaveError {}
