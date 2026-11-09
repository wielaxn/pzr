//! Every name the stock owns, so that the engine can refuse to declare a setting the stock already has.

use pz_data_options::{ClientOptions, SandboxOptions, ServerOptions};

use crate::logic::stock_binding_names::STOCK_BINDING_NAMES;

/// The stock file an option belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StockFile {
	/// The client options, `options.ini`.
	ClientOptions,
	/// The server options, `<server>.ini`.
	ServerIni,
	/// The sandbox variables, `<server>_SandboxVars.lua`.
	SandboxVars,
	/// The key bindings, `Lua/keysB42.ini` (written by the shipped Lua).
	KeyBindings,
}

impl StockFile {
	/// The file's name as people say it.
	pub fn file_name(self) -> &'static str {
		match self {
			StockFile::ClientOptions => "options.ini",
			StockFile::ServerIni => "servertest.ini",
			StockFile::SandboxVars => "servertest_SandboxVars.lua",
			StockFile::KeyBindings => "keysB42.ini",
		}
	}
}

/// One option name and the file it is in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StockName {
	pub name: String,
	pub file: StockFile,
}

/// Every option of the three stock files, in file order (the client's 157 keys, the server's options, the sandbox variables).
pub fn stock_option_names() -> Vec<StockName> {
	let client = ClientOptions::new();
	let server = ServerOptions::new();
	let sandbox = SandboxOptions::new();
	let named = |file: StockFile| {
		move |name: &str| StockName {
			name: name.to_owned(),
			file,
		}
	};
	let mut names: Vec<StockName> =
		client.defs().iter().map(|def| named(StockFile::ClientOptions)(&def.name)).collect();
	names.extend(server.options().defs().iter().map(|def| named(StockFile::ServerIni)(&def.name)));
	names.extend(
		sandbox.options().defs().iter().map(|def| named(StockFile::SandboxVars)(&def.name)),
	);
	names
}

/// The actions the stock binds keys to (the 83 base names), as stock names: the engine's key actions must not repeat them.
pub fn stock_key_binding_names() -> Vec<StockName> {
	STOCK_BINDING_NAMES
		.iter()
		.map(|name| StockName {
			name: (*name).to_owned(),
			file: StockFile::KeyBindings,
		})
		.collect()
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_three_files_list_the_options_the_specs_count() {
		let names = stock_option_names();
		let count = |file| names.iter().filter(|name| name.file == file).count();
		assert_eq!(count(StockFile::ClientOptions), 157, "spec/data/client-options.md C1");
		assert_eq!(count(StockFile::ServerIni), 144, "spec/data/server-options.md");
		assert_eq!(count(StockFile::SandboxVars), 269, "spec/data/sandbox-options.md");
	}

	#[test]
	fn the_toggles_the_player_controls_read_are_client_options() {
		let names = stock_option_names();
		for wanted in ["toggleToRun", "toggleToSprint", "dblTapJogToSprint"] {
			assert!(
				names
					.iter()
					.any(|name| name.name == wanted && name.file == StockFile::ClientOptions),
				"{wanted}"
			);
		}
	}
}
