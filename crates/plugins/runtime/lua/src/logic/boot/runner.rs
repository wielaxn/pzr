//! Running the files: the shared state, `require`, the per-file error handling and the log lines.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;

use pz_lua::{Function, LogEntry, LogKind, Lua, LuaError, Value};

use super::files::{LuaFile, Pass};
use super::report::{BootReport, FileOutcome, FileReport, MissingModule, missing_name_in};
use super::shim_source::LOADER_CHUNK;

/// The end of the text a placeholder logs (`crate::logic::stubs`).
const PLACEHOLDER_SUFFIX: &str = " is not implemented yet";
/// Log entries other than placeholder calls are kept only up to this many lines.
const OTHER_LOG_LIMIT: usize = 500;

/// When the folders of a boot become known to `require`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Registration {
	/// Every folder of the boot is known from the start (the dedicated server).
	#[default]
	AllAtOnce,
	/// A folder is known only once its own loading has started, so a file of an earlier folder that requires a file of a later one
	/// gets a warning and nothing back (the client; spec/ui/boot-and-flow.md B2).
	FolderByFolder,
	/// The dedicated server's folders are known from the start; the client's files are listed too but known to `require` only once the boot
	/// has ended, so a probe script on a server can load an interface class by name (the stock's server answers such a require).
	ClientFilesAfterBoot,
}

/// A file that is running right now.
struct Running {
	index: usize,
	placeholders: Vec<String>,
}

#[derive(Default)]
struct Shared {
	files: Vec<LuaFile>,
	/// Lower-cased module name to file index; the first file with a name wins (shared before server).
	modules: HashMap<String, usize>,
	running: Vec<Running>,
	finished: Vec<FileReport>,
	missing_modules: Vec<MissingModule>,
	placeholder_calls: BTreeMap<String, usize>,
	log: Vec<String>,
	other_log_entries: usize,
	registration: Registration,
	/// The folder whose files are being run; none before the first file.
	opened: Option<Pass>,
	/// Whether `require` may find the client's files (see [`Registration::ClientFilesAfterBoot`]).
	client_files_open: bool,
}

impl Shared {
	/// Whether `require` may find the file now.
	fn is_known(
		&self,
		index: usize,
	) -> bool {
		match (self.registration, self.opened) {
			(Registration::FolderByFolder, Some(opened)) => self.files[index].pass <= opened,
			(Registration::FolderByFolder, None) => false,
			(Registration::AllAtOnce, _) => true,
			(Registration::ClientFilesAfterBoot, _) => {
				self.client_files_open || self.files[index].pass != Pass::Client
			}
		}
	}

	fn current_path(&self) -> String {
		self.running
			.last()
			.map_or_else(|| "(boot)".to_string(), |r| self.files[r.index].display_path())
	}

	fn note_log_entry(
		&mut self,
		entry: &LogEntry,
	) {
		if entry.kind == LogKind::Exception
			&& let Some(name) = entry.message.strip_suffix(PLACEHOLDER_SUFFIX)
		{
			*self.placeholder_calls.entry(name.to_string()).or_default() += 1;
			if let Some(running) = self.running.last_mut()
				&& !running.placeholders.iter().any(|p| p == name)
			{
				running.placeholders.push(name.to_string());
			}
			return;
		}
		self.other_log_entries += 1;
		if self.other_log_entries <= OTHER_LOG_LIMIT {
			let path = self.current_path();
			self.log.push(format!("ERROR: {path}> {}\n{}", entry.message, entry.lua_stack));
		}
	}
}

/// Runs the files of a boot, and later the files of a folder the boot left for a later time.
pub struct Runner {
	shared: Rc<RefCell<Shared>>,
	/// The loader chunk's function that runs the file at an index once; made when the first folder runs.
	load_index: RefCell<Option<Function>>,
}

impl Runner {
	pub fn new(
		lua: &Lua,
		files: Vec<LuaFile>,
		registration: Registration,
	) -> Runner {
		let mut shared = Shared {
			registration,
			..Shared::default()
		};
		for (index, file) in files.iter().enumerate() {
			shared.modules.entry(file.module_name().to_ascii_lowercase()).or_insert(index);
		}
		shared.files = files;
		let shared = Rc::new(RefCell::new(shared));
		let sink = shared.clone();
		lua.set_logger(move |entry| sink.borrow_mut().note_log_entry(entry));
		Runner {
			shared,
			load_index: RefCell::new(None),
		}
	}

	/// From now on `require` finds the client's files too (a no-op unless the boot registered them for this).
	pub fn open_client_files(&self) {
		self.shared.borrow_mut().client_files_open = true;
	}

	/// Runs the files of the folders `passes` in file order, installing `require` first when no folder has run yet. A file that already ran does not
	/// run again.
	pub fn run_passes(
		&self,
		lua: &Lua,
		passes: &[Pass],
	) -> Result<(), LuaError> {
		let load_index = self.loader(lua)?;
		let count = self.shared.borrow().files.len();
		for index in 0..count {
			if !passes.contains(&self.shared.borrow().files[index].pass) {
				continue;
			}
			self.open_folder_of(index);
			load_index.call(&[Value::Number(index as f64)])?;
		}
		Ok(())
	}

	fn loader(
		&self,
		lua: &Lua,
	) -> Result<Function, LuaError> {
		if let Some(made) = self.load_index.borrow().clone() {
			return Ok(made);
		}
		let made = self.install_loader(lua)?;
		*self.load_index.borrow_mut() = Some(made.clone());
		Ok(made)
	}

	/// Moves what the runner recorded into `report`: the files, the failed requires, the placeholders the files called and the log.
	pub fn collect_into(
		&self,
		report: &mut BootReport,
	) {
		let mut shared = self.shared.borrow_mut();
		report.files.append(&mut shared.finished);
		report.missing_modules.append(&mut shared.missing_modules);
		report.placeholder_calls = std::mem::take(&mut shared.placeholder_calls);
		report.log.append(&mut shared.log);
	}

	/// Adds the placeholders called since [`Runner::collect_into`] (by the start events, say) to the report's counts.
	pub fn add_late_placeholders_to(
		&self,
		report: &mut BootReport,
	) {
		let mut shared = self.shared.borrow_mut();
		for (name, calls) in std::mem::take(&mut shared.placeholder_calls) {
			*report.placeholder_calls.entry(name).or_default() += calls;
		}
		report.log.append(&mut shared.log);
	}

	fn open_folder_of(
		&self,
		index: usize,
	) {
		let mut shared = self.shared.borrow_mut();
		shared.opened = Some(shared.files[index].pass);
	}

	/// Compiles the loader chunk with the three host functions, sets the global `require`, returns `load_index`.
	fn install_loader(
		&self,
		lua: &Lua,
	) -> Result<Function, LuaError> {
		let find = lua.create_function({
			let shared = self.shared.clone();
			move |_, args| Ok(find_module(&shared, &args))
		});
		let run = lua.create_function({
			let shared = self.shared.clone();
			move |lua, args| Ok(run_file(lua, &shared, &args))
		});
		let missing = lua.create_function({
			let shared = self.shared.clone();
			move |_, args| {
				note_missing_module(&shared, &args);
				Ok(Vec::new())
			}
		});
		let results = lua.load(LOADER_CHUNK, "=boot-loader")?.call(&[
			Value::Function(find),
			Value::Function(run),
			Value::Function(missing),
		])?;
		let mut results = results.into_iter();
		match (results.next(), results.next()) {
			(Some(require @ Value::Function(_)), Some(Value::Function(load_index))) => {
				lua.globals().set_str("require", &require)?;
				Ok(load_index)
			}
			_ => Err(LuaError::host("the boot loader chunk returned the wrong values")),
		}
	}
}

/// `find(name)`: the index of the file a module name stands for, or nothing.
fn find_module(
	shared: &Rc<RefCell<Shared>>,
	args: &[Value],
) -> Vec<Value> {
	let Some(name) = args.first().and_then(Value::as_text) else {
		return Vec::new();
	};
	let shared = shared.borrow();
	match shared.modules.get(&name.to_ascii_lowercase()) {
		Some(&index) if shared.is_known(index) => vec![Value::Number(index as f64)],
		_ => Vec::new(),
	}
}

fn note_missing_module(
	shared: &Rc<RefCell<Shared>>,
	args: &[Value],
) {
	let module =
		args.first().and_then(Value::as_text).unwrap_or_else(|| "(not a name)".to_string());
	let mut shared = shared.borrow_mut();
	let requirer = shared.current_path();
	shared.log.push(format!("WARN : Lua {requirer}> require(\"{module}\") failed"));
	shared.missing_modules.push(MissingModule {
		requirer,
		module,
	});
}

/// `run(index)`: compiles and runs one file; every failure is recorded and logged, none is raised.
fn run_file(
	lua: &Lua,
	shared: &Rc<RefCell<Shared>>,
	args: &[Value],
) -> Vec<Value> {
	let Some(index) = args.first().and_then(Value::as_number).map(|n| n as usize) else {
		return Vec::new();
	};
	let (file, via_require) = {
		let mut state = shared.borrow_mut();
		let via_require = !state.running.is_empty();
		state.running.push(Running {
			index,
			placeholders: Vec::new(),
		});
		(state.files[index].clone(), via_require)
	};
	let (outcome, returned) = compile_and_run(lua, &file);
	finish_file(shared, &file, outcome, via_require, index);
	returned.into_iter().take(1).collect()
}

fn compile_and_run(
	lua: &Lua,
	file: &LuaFile,
) -> (FileOutcome, Vec<Value>) {
	let bytes = match std::fs::read(&file.path) {
		Ok(bytes) => bytes,
		Err(e) => return (FileOutcome::Unreadable(e.to_string()), Vec::new()),
	};
	let chunk_name = format!("@{}", file.display_path());
	let function = match lua.load_file_bytes(&bytes, &chunk_name) {
		Ok(function) => function,
		Err(error) => {
			return (FileOutcome::SyntaxError(error.message().to_string()), Vec::new());
		}
	};
	match function.call(&[]) {
		Ok(values) => (FileOutcome::Loaded, values),
		Err(error) => (FileOutcome::RuntimeError(error_text(&error)), Vec::new()),
	}
}

/// The message of a runtime error; the traceback follows on later lines.
fn error_text(error: &LuaError) -> String {
	error.to_string()
}

fn finish_file(
	shared: &Rc<RefCell<Shared>>,
	file: &LuaFile,
	outcome: FileOutcome,
	via_require: bool,
	index: usize,
) {
	let mut state = shared.borrow_mut();
	let running = state.running.pop();
	debug_assert!(running.as_ref().is_some_and(|r| r.index == index));
	let placeholders = running.map(|r| r.placeholders).unwrap_or_default();
	let path = file.display_path();
	match &outcome {
		FileOutcome::Loaded => {}
		FileOutcome::Unreadable(text) => {
			state.log.push(format!("SEVERE: Error found in LUA file: {path}\n{text}"))
		}
		FileOutcome::SyntaxError(text) => {
			state.log.push(format!("SEVERE: Error found in LUA file: {path}\n{text}"))
		}
		FileOutcome::RuntimeError(text) => {
			state.log.push(format!("ERROR: Lua {path}> Exception thrown\n{text}"))
		}
	}
	let missing = match &outcome {
		FileOutcome::RuntimeError(text) => missing_name_in(text),
		_ => None,
	};
	state.finished.push(FileReport {
		pass: file.pass,
		path,
		via_require,
		outcome,
		missing,
		placeholders,
	});
}
