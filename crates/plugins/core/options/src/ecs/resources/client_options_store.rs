//! The client options (`options.ini`): every one of the 157 keys, with the stock's ranges and word lists.

use std::path::{Path, PathBuf};

use pz_data_options::ClientOptions;

use crate::logic::file_io::write_atomically;
use crate::logic::names::{canonical_name, near_names};
use crate::types::option_error::OptionsError;

/// The name of the file in messages.
pub const CLIENT_FILE_LABEL: &str = "options.ini";
/// The system language the file's empty `language` becomes (upper case); the host's real language is not looked up so that a run does not
/// depend on the machine's locale.
const SYSTEM_LANGUAGE: &str = "en";

/// The client options of a run.
///
/// Two copies are kept: the current values (the file, then the command line's `option.` overrides, then every later change) and the
/// values for the file (the file, then every later change). A value given only for this run is never written back by a later save of
/// another option.
#[derive(Debug, Clone)]
pub struct ClientOptionsStore {
	current: ClientOptions,
	for_file: ClientOptions,
	path: Option<PathBuf>,
	unsaved: bool,
	/// Whether the values came from the text of an existing file (false on a first run).
	read_from_file: bool,
}

impl ClientOptionsStore {
	/// Every option at the stock's default, with no file behind it.
	pub fn defaults() -> ClientOptionsStore {
		ClientOptionsStore {
			current: ClientOptions::new(),
			for_file: ClientOptions::new(),
			path: None,
			unsaved: false,
			read_from_file: false,
		}
	}

	/// The options a file's text sets (the stock's load rules: a rejected value keeps the default, an unknown key is ignored); no text is
	/// no file, which is the defaults. `path` is where a save writes.
	pub fn from_file_text(
		path: Option<PathBuf>,
		text: Option<&str>,
	) -> Result<ClientOptionsStore, OptionsError> {
		let mut store = ClientOptionsStore::defaults();
		if let Some(text) = text {
			if !store.current.read_ini_text(text, SYSTEM_LANGUAGE) {
				return Err(OptionsError::Unreadable {
					path: path_label(path.as_deref()),
				});
			}
			store.for_file = store.current.clone();
			store.read_from_file = true;
		}
		store.path = path;
		Ok(store)
	}

	/// Gives values for this run only (the `option.NAME=VALUE` pairs). A name or value the stock refuses is an error.
	pub fn apply_overrides(
		&mut self,
		pairs: &[(String, String)],
	) -> Result<(), OptionsError> {
		for (name, text) in pairs {
			let name = self.spelled(name)?;
			if !self.current.set_text(&name, text) {
				return Err(rejected(name, text));
			}
		}
		Ok(())
	}

	/// The options with their current values.
	pub fn options(&self) -> &ClientOptions {
		&self.current
	}

	/// The current value of an option as the file spells it.
	pub fn value(
		&self,
		name: &str,
	) -> Option<&str> {
		self.current.value(name)
	}

	/// Changes an option for good: the current value and the value for the file. A name that is not an option or a value the stock
	/// refuses is an error and changes nothing.
	pub fn set(
		&mut self,
		name: &str,
		text: &str,
	) -> Result<(), OptionsError> {
		let name = self.spelled(name)?;
		if !self.current.set_text(&name, text) {
			return Err(rejected(name, text));
		}
		self.for_file.set_text(&name, text);
		self.unsaved = true;
		Ok(())
	}

	/// Whether the options came from an existing file; false on a first run, when every option has its default.
	pub fn read_from_file(&self) -> bool {
		self.read_from_file
	}

	/// What the stock does right after it reads the options (spec/ui/options.md O4, O6): the file is written at once, so every start
	/// leaves it in the stock's format. A first run starts the file from the fresh file's values (the zoom levels of a fresh install,
	/// the system language). Nothing is written without a file path.
	pub fn write_at_start(&mut self) -> Result<bool, OptionsError> {
		if !self.read_from_file {
			let fresh = ClientOptions::fresh_file_text(SYSTEM_LANGUAGE);
			self.for_file.read_ini_text(&fresh, SYSTEM_LANGUAGE);
		}
		self.save()
	}

	/// Whether a change was made since the file was read or last saved.
	pub fn has_unsaved_changes(&self) -> bool {
		self.unsaved
	}

	/// The file as the stock writes it (version line, keys in alphabetical order ignoring case, no comments).
	pub fn file_text(&self) -> String {
		self.for_file.to_ini_text()
	}

	/// Where a save writes, if anywhere.
	pub fn path(&self) -> Option<&Path> {
		self.path.as_deref()
	}

	/// Writes the file (atomically) and says whether it did: nothing is written without a file path.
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
		let names = || self.current.defs().iter().map(|def| def.name.as_str());
		match canonical_name(names(), name) {
			Some(found) => Ok(found.to_owned()),
			None => Err(OptionsError::UnknownOption {
				file: CLIENT_FILE_LABEL,
				name: name.to_owned(),
				known_near: near_names(names(), name),
			}),
		}
	}
}

fn rejected(
	name: String,
	text: &str,
) -> OptionsError {
	OptionsError::Rejected {
		file: CLIENT_FILE_LABEL,
		name,
		text: text.to_owned(),
	}
}

fn path_label(path: Option<&Path>) -> String {
	path.map_or_else(|| CLIENT_FILE_LABEL.to_owned(), |path| path.display().to_string())
}
