//! Which files a run reads its stock options from.

use std::path::{Path, PathBuf};

/// The file name of the client options in the cache folder.
pub const CLIENT_OPTIONS_FILE: &str = "options.ini";
/// The folder of the server files in the cache folder.
pub const SERVER_FOLDER: &str = "Server";
/// The name of the server a single-player or test game is set up as (the stock's default server name).
pub const DEFAULT_SERVER_NAME: &str = "servertest";
/// The end of the sandbox variables file's name after the server name.
pub const SANDBOX_FILE_SUFFIX: &str = "_SandboxVars.lua";
/// The folder of the files the shipped Lua keeps in the cache folder.
pub const LUA_FOLDER: &str = "Lua";
/// The key bindings file's name in [`LUA_FOLDER`].
pub const KEY_BINDINGS_FILE: &str = "keysB42.ini";

/// The files of stock options a run may read (the key bindings) and read and write back (the other three). A file that is not named is not read and not written: the options
/// are the stock's defaults. The engine never picks the real `~/Zomboid` by itself; the host names a scratch or cache folder.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OptionFiles {
	/// The client options file (`options.ini`).
	pub client: Option<PathBuf>,
	/// The server options file (`<server>.ini`).
	pub server: Option<PathBuf>,
	/// The sandbox variables file (`<server>_SandboxVars.lua`).
	pub sandbox: Option<PathBuf>,
	/// The key bindings file (`Lua/keysB42.ini`), which the shipped Lua writes; the engine only reads it.
	pub keys: Option<PathBuf>,
}

impl OptionFiles {
	/// No file: every option at the stock's default.
	pub const NONE: OptionFiles = OptionFiles {
		client: None,
		server: None,
		sandbox: None,
		keys: None,
	};

	/// The files the stock keeps in a cache folder: `options.ini`, `Lua/keysB42.ini`, and `Server/servertest.ini` and
	/// `Server/servertest_SandboxVars.lua`.
	pub fn in_cache_folder(folder: &Path) -> OptionFiles {
		OptionFiles {
			client: Some(folder.join(CLIENT_OPTIONS_FILE)),
			keys: Some(folder.join(LUA_FOLDER).join(KEY_BINDINGS_FILE)),
			..OptionFiles::server_files(folder, DEFAULT_SERVER_NAME)
		}
	}

	/// Only the files of one named server in a cache folder (a dedicated server has no client options): `Server/<name>.ini` and
	/// `Server/<name>_SandboxVars.lua`.
	pub fn server_files(
		folder: &Path,
		server_name: &str,
	) -> OptionFiles {
		let server_folder = folder.join(SERVER_FOLDER);
		OptionFiles {
			server: Some(server_folder.join(format!("{server_name}.ini"))),
			sandbox: Some(server_folder.join(format!("{server_name}{SANDBOX_FILE_SUFFIX}"))),
			..OptionFiles::NONE
		}
	}

	/// The same files but with the client options from this one file (`--options FILE`).
	pub fn with_client_file(
		mut self,
		file: PathBuf,
	) -> OptionFiles {
		self.client = Some(file);
		self
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_cache_folder_holds_the_three_files_where_the_stock_keeps_them() {
		let files = OptionFiles::in_cache_folder(Path::new("/scratch/cache"));
		assert_eq!(files.client.as_deref(), Some(Path::new("/scratch/cache/options.ini")));
		assert_eq!(files.keys.as_deref(), Some(Path::new("/scratch/cache/Lua/keysB42.ini")));
		assert_eq!(
			files.server.as_deref(),
			Some(Path::new("/scratch/cache/Server/servertest.ini"))
		);
		assert_eq!(
			files.sandbox.as_deref(),
			Some(Path::new("/scratch/cache/Server/servertest_SandboxVars.lua"))
		);
	}

	#[test]
	fn a_named_server_has_its_own_files_and_a_dedicated_server_reads_no_client_file() {
		let files = OptionFiles::server_files(Path::new("/c"), "myserver");
		assert_eq!(files.server.as_deref(), Some(Path::new("/c/Server/myserver.ini")));
		assert_eq!(files.sandbox.as_deref(), Some(Path::new("/c/Server/myserver_SandboxVars.lua")));
		assert!(files.client.is_none() && files.keys.is_none());
	}

	#[test]
	fn one_file_can_replace_the_client_options_file() {
		let files = OptionFiles::NONE.with_client_file(PathBuf::from("mine.ini"));
		assert_eq!(files.client.as_deref(), Some(Path::new("mine.ini")));
		assert!(files.server.is_none());
	}
}
