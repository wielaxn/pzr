//! Text as the save format stores it: bytes, not guaranteed UTF-8.

use std::fmt;

/// A save-file string. Kept as bytes so that a name with invalid UTF-8 still round-trips
/// (spec save.encoding.001, E3).
#[derive(Clone, PartialEq, Eq, Default, Hash)]
pub struct SaveString(pub Vec<u8>);

impl SaveString {
	/// The raw bytes.
	pub fn as_bytes(&self) -> &[u8] {
		&self.0
	}

	/// The text, with invalid UTF-8 replaced.
	pub fn to_text(&self) -> String {
		String::from_utf8_lossy(&self.0).into_owned()
	}
}

impl From<&str> for SaveString {
	fn from(text: &str) -> Self {
		Self(text.as_bytes().to_vec())
	}
}

impl fmt::Debug for SaveString {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		write!(f, "{:?}", self.to_text())
	}
}
