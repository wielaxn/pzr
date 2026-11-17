//! What the stock layer found: the values of the stock arguments that our programs act on.

use std::net::Ipv4Addr;
use std::path::PathBuf;

/// The stock arguments with an effect. Each is `None` or `false` when the line did not give it; the later of two equal arguments wins.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StockArgs {
	/// `-cachedir=`: the folder every file of the run lives in, made absolute (not yet created).
	pub cache_folder: Option<PathBuf>,
	/// `-nosound`: the client starts without a sound system.
	pub no_sound: bool,
	/// `-debug`, `-imgui` and `-imguidebugviewports`: debug mode is on for the run (spec/ui/debug-mode.md DB1, DB4).
	pub debug: bool,
	/// `-servername`: the server's name.
	pub server_name: Option<String>,
	/// `-ip`: the address the server's socket binds to.
	pub bind_address: Option<Ipv4Addr>,
	/// `-port`: the server's main UDP port (out-of-range values are already the default).
	pub port: Option<u16>,
	/// `+connect`: the server the client joins when the menu shows, as the words gave it (`ip:port`, not yet checked).
	pub connect_address: Option<String>,
	/// `+password`: the password of the join.
	pub password: Option<String>,
}
