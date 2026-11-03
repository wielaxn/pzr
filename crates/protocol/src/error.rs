//! Why decoding or encoding a message failed. Malformed input always ends here, never in a panic.

use std::fmt;

/// A decode or encode failure. Carries what went wrong, in protocol terms.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProtocolError {
    /// The input ended before a field was complete.
    Truncated {
        /// Bytes the field needed.
        needed: usize,
        /// Bytes that were left.
        available: usize,
    },
    /// A field holds a value the spec does not allow (a negative count, a flag byte other than 0 or 1, ...).
    InvalidValue(&'static str),
    /// A tag byte names a variant this codec does not decode. The caller keeps the bytes undecoded.
    UnsupportedVariant {
        /// Which tag.
        what: &'static str,
        /// Its value.
        value: u32,
    },
    /// Bytes were left over after a message that has a fixed length.
    TrailingBytes {
        /// How many.
        count: usize,
    },
    /// A value does not fit the width the wire gives it (a list longer than its count field, a string over 32,767 bytes).
    TooLong {
        /// Which field.
        what: &'static str,
    },
    /// Lua tables nested deeper than the limit.
    NestingTooDeep,
    /// A string field is not valid UTF-8.
    InvalidUtf8,
    /// A compressed stream is damaged, cut short or too large.
    BadCompressedStream(&'static str),
}

impl fmt::Display for ProtocolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Truncated { needed, available } => {
                write!(f, "truncated: needed {needed} bytes, {available} left")
            }
            Self::InvalidValue(what) => write!(f, "invalid value: {what}"),
            Self::UnsupportedVariant { what, value } => write!(f, "unsupported {what} {value}"),
            Self::TrailingBytes { count } => write!(f, "{count} trailing bytes"),
            Self::TooLong { what } => write!(f, "{what} too long for the wire format"),
            Self::NestingTooDeep => write!(f, "tables nested too deep"),
            Self::InvalidUtf8 => write!(f, "string is not valid UTF-8"),
            Self::BadCompressedStream(why) => write!(f, "bad compressed stream: {why}"),
        }
    }
}

impl std::error::Error for ProtocolError {}

/// Result of a protocol decode or encode.
pub type Result<T> = std::result::Result<T, ProtocolError>;
