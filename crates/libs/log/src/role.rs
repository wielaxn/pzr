//! Which kind of process writes the logs.

/// The two kinds of process: the start-up levels, the file names and the `st:` field differ.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Role {
	Client,
	Server,
}

/// The default size limit of the console file in a client, in KB (spec LG21).
pub const CLIENT_CONSOLE_LIMIT_KB: u64 = 5_120;
/// The default size limit of the console file on a server, in KB (spec LG21).
pub const SERVER_CONSOLE_LIMIT_KB: u64 = 20_480;

impl Role {
	/// The console file's name in the cache folder (spec LG17).
	pub const fn console_file_name(self) -> &'static str {
		match self {
			Role::Client => "console.txt",
			Role::Server => "server-console.txt",
		}
	}

	/// The name of the DebugLog file, before the stamp and the extension (spec LG18).
	pub const fn debug_log_name(self) -> &'static str {
		match self {
			Role::Client => "DebugLog",
			Role::Server => "DebugLog-server",
		}
	}

	/// The console file's size limit when nothing sets one, in KB.
	pub const fn default_console_limit_kb(self) -> u64 {
		match self {
			Role::Client => CLIENT_CONSOLE_LIMIT_KB,
			Role::Server => SERVER_CONSOLE_LIMIT_KB,
		}
	}

	/// True when lines carry the `st:` field.
	pub const fn shows_server_time(self) -> bool {
		matches!(self, Role::Server)
	}
}
