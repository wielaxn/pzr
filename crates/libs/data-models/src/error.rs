//! The error type of the model and animation readers.

use std::fmt;

/// Why a model or animation file could not be read.
///
/// Every variant carries the byte offset in the file where the reader gave up, so a bad stock file or mod file
/// can be found with a hex dump.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelError {
	/// The file does not start with the signature of the format the reader was asked for.
	WrongSignature { expected: &'static str },
	/// The file ended while the reader still needed `what`.
	UnexpectedEnd { what: &'static str, offset: usize },
	/// The text at `offset` is not a number where `what` should be.
	BadNumber { what: &'static str, offset: usize },
	/// A word or a brace that the format does not allow at this place.
	Unexpected { what: &'static str, offset: usize },
	/// A count in the file is larger than the file can hold.
	CountTooLarge { what: &'static str, offset: usize },
	/// An index points outside the list it indexes.
	IndexOutOfRange { what: &'static str, offset: usize },
	/// An animation key kind or key length the reader does not know.
	UnsupportedKey { key_kind: u32, values: u32 },
	/// A feature of the format that is not read (for example a compressed array of an unknown encoding).
	Unsupported { what: &'static str },
}

impl fmt::Display for ModelError {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Self::WrongSignature { expected } => write!(f, "not a {expected} file"),
			Self::UnexpectedEnd { what, offset } => {
				write!(f, "file ends at byte {offset} where {what} was expected")
			}
			Self::BadNumber { what, offset } => {
				write!(f, "byte {offset}: {what} is not a number")
			}
			Self::Unexpected { what, offset } => write!(f, "byte {offset}: unexpected {what}"),
			Self::CountTooLarge { what, offset } => {
				write!(f, "byte {offset}: {what} is larger than the file")
			}
			Self::IndexOutOfRange { what, offset } => {
				write!(f, "byte {offset}: {what} is out of range")
			}
			Self::UnsupportedKey { key_kind, values } => {
				write!(
					f,
					"animation key kind {key_kind} with {values} values is not read"
				)
			}
			Self::Unsupported { what } => write!(f, "{what} is not read"),
		}
	}
}

impl std::error::Error for ModelError {}
