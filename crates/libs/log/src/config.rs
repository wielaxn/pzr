//! How a process sets the logs up: the one struct `Logger::start` reads.

use std::path::PathBuf;
use std::sync::Arc;

use crate::clock::{Clock, SystemClock};
use crate::compat::console_limit_kb;
use crate::identity::Identity;
use crate::level::Level;
use crate::role::Role;

/// The size every `Logs/` file restarts at, in KB (spec LG21 (2)).
pub const LOG_FILE_LIMIT_KB: u64 = 10_000;
/// How many lines the ring keeps.
pub const DEFAULT_RING_LINES: usize = 2_000;

/// Settings of the compat set (the stock's files).
#[derive(Debug, Clone)]
pub struct CompatConfig {
	/// `--log-compat=on|off`; on by default.
	pub enabled: bool,
	/// Also write each console line to standard output, as the stock does.
	pub console_stdout: bool,
	/// Debug mode: every category at General, DetailedInfo on (spec LG5).
	pub debug_mode: bool,
	/// `-useTimeStampedLogFileNames`: put the start stamp in the file names.
	pub use_time_stamped_file_names: bool,
	/// `-debugLogFile=<prefix>`.
	pub debug_log_prefix: Option<String>,
	/// `-console_dot_txt_size_kb`, already clamped (`console_limit_kb` does it).
	pub console_limit_kb: u64,
	/// Every `Logs/` file restarts at this size in KB.
	pub log_file_limit_kb: u64,
	/// Extension D242: a restarting console file is kept as `<name>.old`.
	pub keep_previous_console_segment: bool,
}

impl CompatConfig {
	/// The stock's defaults for a process of this role.
	pub fn for_role(role: Role) -> CompatConfig {
		CompatConfig {
			enabled: true,
			console_stdout: false,
			debug_mode: false,
			use_time_stamped_file_names: true,
			debug_log_prefix: None,
			console_limit_kb: console_limit_kb(None, role),
			log_file_limit_kb: LOG_FILE_LIMIT_KB,
			keep_previous_console_segment: false,
		}
	}
}

/// What the native set writes (extension D241).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NativeMode {
	/// No native files; the default.
	Off,
	/// Text lines in a file of our own.
	Text,
	/// One JSON object per line.
	Json,
}

/// How much of a call's source the native text line shows (`--log-source`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceDetail {
	/// Module, type, trait, function, file and line.
	Full,
	/// Type and function.
	Short,
	/// The category only.
	None,
}

/// Settings of the native set.
#[derive(Debug, Clone)]
pub struct NativeConfig {
	/// `--log-native=off|on|json`.
	pub mode: NativeMode,
	/// The most verbose level written until a filter says otherwise.
	pub level: Level,
	/// How much of the source the text line shows.
	pub source_detail: SourceDetail,
}

impl Default for NativeConfig {
	fn default() -> NativeConfig {
		NativeConfig {
			mode: NativeMode::Off,
			level: Level::Info,
			source_detail: SourceDetail::Full,
		}
	}
}

/// Settings of the ring of the last lines.
#[derive(Debug, Clone, Copy)]
pub struct RingConfig {
	/// How many lines to keep; 0 turns the ring off.
	pub lines: usize,
	/// The most verbose level the ring takes, whatever the filters say.
	pub level: Level,
}

impl Default for RingConfig {
	fn default() -> RingConfig {
		RingConfig {
			lines: 0,
			level: Level::Debug,
		}
	}
}

/// Everything `Logger::start` needs.
#[derive(Clone)]
pub struct LogConfig {
	/// Client or dedicated server.
	pub role: Role,
	/// The cache folder: `console.txt` and `Logs/` are in it, and the native files in `pzr-logs/`.
	pub cache_dir: PathBuf,
	/// What this build is, for the banner and the native header.
	pub identity: Identity,
	/// The compat set.
	pub compat: CompatConfig,
	/// The native set.
	pub native: NativeConfig,
	/// The ring.
	pub ring: RingConfig,
	/// The time source; the machine's unless a test gives one.
	pub clock: Arc<dyn Clock>,
}

impl LogConfig {
	/// Defaults for a role: compat on with the stock's switches at their defaults, native and ring off, the machine's clock.
	pub fn new(role: Role, cache_dir: PathBuf, identity: Identity) -> LogConfig {
		LogConfig {
			role,
			cache_dir,
			identity,
			compat: CompatConfig::for_role(role),
			native: NativeConfig::default(),
			ring: RingConfig::default(),
			clock: Arc::new(SystemClock),
		}
	}
}
