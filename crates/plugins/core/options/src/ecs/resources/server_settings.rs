//! The server options (`<server>.ini`): the 144 options a server owner edits, with the stock's defaults and ranges.

use std::path::{Path, PathBuf};

use pz_data_options::{OptionSet, ServerOptions};

use crate::logic::file_io::write_atomically;
use crate::logic::names::{canonical_name, near_names};
use crate::types::option_error::OptionsError;

/// The name of the file in messages.
pub const SERVER_FILE_LABEL: &str = "server ini";

/// The server options of a run: the same two-copy rule as the client options (an override is not written back).
#[derive(Debug, Clone)]
pub struct ServerSettings {
	current: ServerOptions,
	for_file: ServerOptions,
	path: Option<PathBuf>,
	unsaved: bool,
}

impl ServerSettings {
	/// Every option at the stock's default, with no file behind it.
	pub fn defaults() -> ServerSettings {
		ServerSettings {
			current: ServerOptions::new(),
			for_file: ServerOptions::new(),
			path: None,
			unsaved: false,
		}
	}

	/// The options a file's text sets; no text is no file.
	pub fn from_file_text(
		path: Option<PathBuf>,
		text: Option<&str>,
	) -> Result<ServerSettings, OptionsError> {
		let mut settings = ServerSettings::defaults();
		if let Some(text) = text {
			if !settings.current.load_ini_text(text) {
				return Err(OptionsError::Unreadable {
					path: path
						.as_deref()
						.map_or_else(|| SERVER_FILE_LABEL.to_owned(), |p| p.display().to_string()),
				});
			}
			settings.for_file = settings.current.clone();
		}
		settings.path = path;
		Ok(settings)
	}

	/// Gives values for this run only.
	pub fn apply_overrides(
		&mut self,
		pairs: &[(String, String)],
	) -> Result<(), OptionsError> {
		for (name, text) in pairs {
			let name = self.spelled(name)?;
			self.current.set_text(&name, text).map_err(|_| rejected(&name, text))?;
		}
		Ok(())
	}

	/// The options with their definitions and current values.
	pub fn options(&self) -> &OptionSet {
		self.current.options()
	}

	/// The current value of an option as the file spells it.
	pub fn value(
		&self,
		name: &str,
	) -> Option<String> {
		self.current.value_text(name)
	}

	/// Changes an option for good.
	pub fn set(
		&mut self,
		name: &str,
		text: &str,
	) -> Result<(), OptionsError> {
		let name = self.spelled(name)?;
		self.current.set_text(&name, text).map_err(|_| rejected(&name, text))?;
		let _ = self.for_file.set_text(&name, text);
		self.unsaved = true;
		Ok(())
	}

	/// Whether a change was made since the file was read or last saved.
	pub fn has_unsaved_changes(&self) -> bool {
		self.unsaved
	}

	/// The file as the stock writes it.
	pub fn file_text(&self) -> String {
		self.for_file.to_ini_text()
	}

	/// Where a save writes, if anywhere.
	pub fn path(&self) -> Option<&Path> {
		self.path.as_deref()
	}

	/// Writes the file and says whether it did.
	pub fn save(&mut self) -> Result<bool, OptionsError> {
		let Some(path) = &self.path else {
			return Ok(false);
		};
		write_atomically(path, &self.file_text())?;
		self.unsaved = false;
		Ok(true)
	}

	fn spelled(
		&self,
		name: &str,
	) -> Result<String, OptionsError> {
		let names = || self.current.options().defs().iter().map(|def| def.name.as_str());
		match canonical_name(names(), name) {
			Some(found) => Ok(found.to_owned()),
			None => Err(OptionsError::UnknownOption {
				file: SERVER_FILE_LABEL,
				name: name.to_owned(),
				known_near: near_names(names(), name),
			}),
		}
	}
}

fn rejected(
	name: &str,
	text: &str,
) -> OptionsError {
	OptionsError::Rejected {
		file: SERVER_FILE_LABEL,
		name: name.to_owned(),
		text: text.to_owned(),
	}
}
