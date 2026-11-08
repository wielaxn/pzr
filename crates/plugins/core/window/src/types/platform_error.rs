//! Why the platform could not start or open a window.

use std::fmt;

/// An error of the window library, with what was being done.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlatformError(pub String);

impl fmt::Display for PlatformError {
	fn fmt(
		&self,
		f: &mut fmt::Formatter<'_>,
	) -> fmt::Result {
		f.write_str(&self.0)
	}
}

impl std::error::Error for PlatformError {}

impl PlatformError {
	/// An error that says `what` failed because of `reason`.
	pub fn failed(
		what: &str,
		reason: impl fmt::Display,
	) -> PlatformError {
		PlatformError(format!("{what}: {reason}"))
	}
}
