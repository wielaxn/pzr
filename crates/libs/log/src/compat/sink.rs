//! The compat sink: the console file, the DebugLog file and standard output, in the stock's line shapes.

use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use super::file_names::LogFileNames;
use super::levels::CompatLevels;
use super::limited_file::LimitedFile;
use super::line::{LineParts, console_line, debug_log_line};
use super::rotation::rotate_logs;
use crate::clock::Clock;
use crate::config::CompatConfig;
use crate::context;
use crate::role::Role;
use crate::stock_category::StockCategory;
use crate::stock_level::StockLevel;
use std::sync::Arc;

/// The folder of the log files, under the cache folder (spec LG17).
const LOGS_FOLDER: &str = "Logs";
const BYTES_PER_KB: u64 = 1024;

/// One line for the compat set.
#[derive(Debug, Clone, Copy)]
pub struct StockEvent<'a> {
	/// The stock category.
	pub category: StockCategory,
	/// The level the line is written at.
	pub level: StockLevel,
	/// The caller shown after ` at `, if the line has one.
	pub caller: Option<&'a str>,
	/// The message.
	pub text: &'a str,
}

/// Writes the compat set. Its category levels decide what is written; the call site cache asks it through `wants`.
#[derive(Debug)]
pub struct CompatSink {
	levels: CompatLevels,
	role: Role,
	clock: Arc<dyn Clock>,
	console: Mutex<LimitedFile>,
	debug_log: Mutex<LimitedFile>,
	to_stdout: bool,
	names: LogFileNames,
	logs_dir: PathBuf,
	write_errors: AtomicU64,
}

impl CompatSink {
	/// Moves the previous run's `Logs/` files into `Logs/logs_<stamp>/`, then opens the console file and the DebugLog file.
	pub fn open(
		role: Role,
		cache_dir: &Path,
		config: &CompatConfig,
		clock: Arc<dyn Clock>,
	) -> io::Result<CompatSink> {
		let logs_dir = cache_dir.join(LOGS_FOLDER);
		std::fs::create_dir_all(&logs_dir)?;
		rotate_logs(&logs_dir, clock.as_ref())?;
		let names = LogFileNames::new(
			&clock.now().file_stamp(),
			config.use_time_stamped_file_names,
			config.debug_log_prefix.as_deref(),
		);
		let console_limit = config.console_limit_kb * BYTES_PER_KB;
		let log_limit = config.log_file_limit_kb * BYTES_PER_KB;
		let console_path = cache_dir.join(role.console_file_name());
		let debug_path = logs_dir.join(names.file_name(role.debug_log_name()));
		Ok(CompatSink {
			levels: CompatLevels::at_start(role, config.debug_mode),
			role,
			console: Mutex::new(LimitedFile::create(
				&console_path,
				console_limit,
				config.keep_previous_console_segment,
			)?),
			debug_log: Mutex::new(LimitedFile::create(&debug_path, log_limit, false)?),
			to_stdout: config.console_stdout,
			names,
			logs_dir,
			write_errors: AtomicU64::new(0),
			clock,
		})
	}

	/// The category levels.
	pub fn levels(&self) -> &CompatLevels {
		&self.levels
	}

	/// How the `Logs/` files of this run are named, for the writers that add files of their own.
	pub fn file_names(&self) -> &LogFileNames {
		&self.names
	}

	/// The `Logs/` folder.
	pub fn logs_dir(&self) -> &Path {
		&self.logs_dir
	}

	/// How many writes failed (a full disk); a sink cannot log its own failure.
	pub fn write_errors(&self) -> u64 {
		self.write_errors.load(Ordering::Relaxed)
	}

	/// True when a line of this category at this level is written.
	pub fn wants(&self, category: StockCategory, level: StockLevel) -> bool {
		self.levels.writes(category, level)
	}

	/// Writes the line to the console file, the DebugLog file and standard output, if its category's level lets it through.
	pub fn write(&self, event: &StockEvent<'_>) {
		if !self.wants(event.category, event.level) {
			return;
		}
		let parts = LineParts {
			level: event.level,
			category: event.category.name(),
			frame: context::frame(),
			server_ms: self
				.role
				.shows_server_time()
				.then(|| self.clock.uptime_millis()),
			caller: event.caller,
			text: event.text,
		};
		let console = console_line(&parts);
		let debug = debug_log_line(&self.clock.now(), &console);
		self.append(&self.console, &console);
		self.append(&self.debug_log, &debug);
		if self.to_stdout {
			self.print(&console);
		}
	}

	fn append(&self, file: &Mutex<LimitedFile>, line: &str) {
		let mut file = file.lock().unwrap_or_else(|e| e.into_inner());
		if file.write_line(line).is_err() {
			self.write_errors.fetch_add(1, Ordering::Relaxed);
		}
	}

	fn print(&self, line: &str) {
		let mut out = io::stdout().lock();
		if writeln!(out, "{line}").is_err() {
			self.write_errors.fetch_add(1, Ordering::Relaxed);
		}
	}
}
