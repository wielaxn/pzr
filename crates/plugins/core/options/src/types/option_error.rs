//! Why an option could not be read, set or saved.

use std::fmt;

/// A problem with the stock options. The message says which file, which option and what is allowed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OptionsError {
	/// A file exists and cannot be read, or cannot be written.
	File {
		path: String,
		reason: String,
	},
	/// A file was read but the stock's reader refuses it as a whole (a line with an empty key).
	Unreadable {
		path: String,
	},
	/// An `option.NAME=VALUE` pair that is not well formed.
	BadOverride {
		text: String,
		reason: String,
	},
	/// No option of this name in the file.
	UnknownOption {
		file: &'static str,
		name: String,
		known_near: Vec<String>,
	},
	/// The option exists and the value is not one it accepts (the option keeps its value).
	Rejected {
		file: &'static str,
		name: String,
		text: String,
	},
}

impl fmt::Display for OptionsError {
	fn fmt(
		&self,
		out: &mut fmt::Formatter<'_>,
	) -> fmt::Result {
		match self {
			OptionsError::File {
				path,
				reason,
			} => write!(out, "{path}: {reason}"),
			OptionsError::Unreadable {
				path,
			} => write!(out, "{path}: the file has a line with an empty key and is not read"),
			OptionsError::BadOverride {
				text,
				reason,
			} => write!(out, "option override {text:?}: {reason}"),
			OptionsError::UnknownOption {
				file,
				name,
				known_near,
			} => {
				write!(out, "{file} has no option named {name:?}")?;
				if !known_near.is_empty() {
					write!(out, " (similar: {})", known_near.join(", "))?;
				}
				Ok(())
			}
			OptionsError::Rejected {
				file,
				name,
				text,
			} => write!(
				out,
				"{file}: {text:?} is not a value of the option {name} (range and word lists: spec/data)"
			),
		}
	}
}

impl std::error::Error for OptionsError {}
