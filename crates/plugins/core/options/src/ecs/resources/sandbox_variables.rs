//! The sandbox variables (`<server>_SandboxVars.lua`): the 269 options that shape a game's world and rules.

use std::path::{Path, PathBuf};

use pz_data_options::{OptionSet, SandboxOptions};

use crate::logic::file_io::write_atomically;
use crate::logic::names::{canonical_name, near_names};
use crate::types::option_error::OptionsError;

/// The name of the file in messages.
pub const SANDBOX_FILE_LABEL: &str = "sandbox variables";

/// The sandbox variables of a run: the same two-copy rule as the client options (an override is not written back).
#[derive(Debug, Clone)]
pub struct SandboxVariables {
	current: SandboxOptions,
	for_file: SandboxOptions,
	path: Option<PathBuf>,
	unsaved: bool,
}

impl SandboxVariables {
	/// Every variable at the stock's default, with no file behind it.
	pub fn defaults() -> SandboxVariables {
		SandboxVariables {
			current: SandboxOptions::new(),
			for_file: SandboxOptions::new(),
			path: None,
			unsaved: false,
		}
	}

	/// The variables a file's text sets; no text is no file.
	pub fn from_file_text(
		path: Option<PathBuf>,
		text: Option<&str>,
	) -> Result<SandboxVariables, OptionsError> {
		let mut variables = SandboxVariables::defaults();
		if let Some(text) = text {
			let label = path
				.as_deref()
				.map_or_else(|| SANDBOX_FILE_LABEL.to_owned(), |p| p.display().to_string());
			variables.current.load_server_file(text).map_err(|_| OptionsError::Unreadable {
				path: label,
			})?;
			variables.for_file = variables.current.clone();
		}
		variables.path = path;
		Ok(variables)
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

	/// The variables with their definitions and current values.
	pub fn options(&self) -> &OptionSet {
		self.current.options()
	}

	/// The current value of a variable as the file spells it.
	pub fn value(
		&self,
		name: &str,
	) -> Option<String> {
		self.current.value_text(name)
	}

	/// Changes a variable for good.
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
		self.for_file.to_server_file_text()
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
				file: SANDBOX_FILE_LABEL,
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
		file: SANDBOX_FILE_LABEL,
		name: name.to_owned(),
		text: text.to_owned(),
	}
}
