//! The debug state of a client (spec/ui/debug-mode.md DB1 to DB4, DB30 to DB33, DB82): the mode flag of the process, the registry of the debug options,
//! the change callbacks the Lua set on options, and the errors the debug-gated calls raised without the flag.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use pz_lua::{MethodSummary, Value};
use pz_options::DebugOptions;

/// The file of the stored values, in the cache folder (DB33).
pub const INI_FILE: &str = "debug-options.ini";
/// The folder of the engine's side files in the cache folder, and the list of the options in it (DB34).
const MESSAGING_FOLDER: &str = "messaging";
const LIST_FILE: &str = "DebugOptions_list.xml";
/// How many error texts are kept (DB82: the last 40, with a count).
pub const KEPT_ERRORS: usize = 40;

/// What a client knows of debug mode.
pub struct DebugState {
	mode: Cell<bool>,
	pub options: RefCell<DebugOptions>,
	/// The function the Lua gave an option to call when its value changes, by the option's place.
	pub change_callbacks: RefCell<HashMap<usize, Value>>,
	errors: RefCell<Vec<String>>,
	error_count: Cell<u32>,
	/// The methods the reflection helpers listed, by the raw name of the `Method` object that stands for each.
	members: RefCell<Vec<MethodSummary>>,
}

impl Default for DebugState {
	fn default() -> Self {
		DebugState {
			mode: Cell::new(false),
			options: RefCell::new(DebugOptions::stock(false)),
			change_callbacks: RefCell::default(),
			errors: RefCell::default(),
			error_count: Cell::new(0),
			members: RefCell::default(),
		}
	}
}

impl DebugState {
	/// Whether the process is in debug mode.
	pub fn mode(&self) -> bool {
		self.mode.get()
	}

	/// Sets the mode of the process, once, at the start: the Lua can not change it (DB4).
	pub fn set_mode(
		&self,
		on: bool,
	) {
		self.mode.set(on);
		self.options.borrow_mut().set_debug_mode(on);
	}

	/// Keeps an error text of a debug-gated call that was refused; the list holds the last [`KEPT_ERRORS`].
	pub fn record_error(
		&self,
		text: String,
	) {
		self.error_count.set(self.error_count.get() + 1);
		let mut errors = self.errors.borrow_mut();
		errors.push(text);
		if errors.len() > KEPT_ERRORS {
			errors.remove(0);
		}
	}

	/// The raw name of the `Method` object that stands for a listed method; the same method is the same object.
	pub fn intern_member(
		&self,
		member: MethodSummary,
	) -> u64 {
		let mut members = self.members.borrow_mut();
		if let Some(place) = members.iter().position(|known| *known == member) {
			return place as u64;
		}
		members.push(member);
		(members.len() - 1) as u64
	}

	/// The method a `Method` object stands for.
	pub fn member(
		&self,
		place: usize,
	) -> Option<MethodSummary> {
		self.members.borrow().get(place).cloned()
	}

	/// What the engine does with the debug options at the start (spec DB33, DB34): reads the stored values from `debug-options.ini` of the cache folder and
	/// writes the list of every option and its value to `messaging/DebugOptions_list.xml`. A client with no cache folder does neither.
	pub fn read_start_files(
		&self,
		cache_folder: Option<&std::path::Path>,
	) {
		let Some(folder) = cache_folder else {
			return;
		};
		if let Ok(text) = std::fs::read_to_string(folder.join(INI_FILE)) {
			self.options.borrow_mut().load_ini(&text);
		}
		let messaging = folder.join(MESSAGING_FOLDER);
		if std::fs::create_dir_all(&messaging).is_ok() {
			let _ = std::fs::write(messaging.join(LIST_FILE), self.options.borrow().list_xml());
		}
	}

	/// How many errors were raised in all.
	pub fn error_count(&self) -> u32 {
		self.error_count.get()
	}

	/// The last errors, oldest first.
	pub fn errors(&self) -> Vec<String> {
		self.errors.borrow().clone()
	}
}
