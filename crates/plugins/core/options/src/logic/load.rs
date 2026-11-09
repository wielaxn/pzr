//! The start-up read: the three files, then the command line's `option.` overrides.

use crate::ecs::resources::client_options_store::ClientOptionsStore;
use crate::ecs::resources::sandbox_variables::SandboxVariables;
use crate::ecs::resources::server_settings::ServerSettings;
use crate::ecs::resources::stock_key_bindings::StockKeyBindings;
use crate::logic::file_io::read_if_present;
use crate::logic::overrides::OptionOverrides;
use crate::types::option_error::OptionsError;
use crate::types::option_files::OptionFiles;

/// The stock options a run starts with.
#[derive(Debug, Clone)]
pub struct LoadedOptions {
	pub client: ClientOptionsStore,
	pub server: ServerSettings,
	pub sandbox: SandboxVariables,
	/// The key bindings the stock's file names (none without a file).
	pub keys: StockKeyBindings,
}

/// Reads the files (a file that is not named or does not exist gives the stock's defaults), then gives the overrides on top. A file that
/// exists and cannot be read, an unknown option name and a value the stock refuses are errors that say which.
///
/// Precedence, lowest first: the stock's default, the file, the command line's `option.` pairs.
pub fn load_options(
	files: &OptionFiles,
	overrides: &OptionOverrides,
) -> Result<LoadedOptions, OptionsError> {
	let mut client = match &files.client {
		Some(path) => ClientOptionsStore::from_file_text(
			Some(path.clone()),
			read_if_present(path)?.as_deref(),
		)?,
		None => ClientOptionsStore::defaults(),
	};
	let mut server = match &files.server {
		Some(path) => {
			ServerSettings::from_file_text(Some(path.clone()), read_if_present(path)?.as_deref())?
		}
		None => ServerSettings::defaults(),
	};
	let mut sandbox = match &files.sandbox {
		Some(path) => {
			SandboxVariables::from_file_text(Some(path.clone()), read_if_present(path)?.as_deref())?
		}
		None => SandboxVariables::defaults(),
	};
	let keys = match &files.keys {
		Some(path) => {
			StockKeyBindings::from_file_text(Some(path.clone()), read_if_present(path)?.as_deref())
		}
		None => StockKeyBindings::defaults(),
	};
	client.apply_overrides(&overrides.client)?;
	server.apply_overrides(&overrides.server)?;
	sandbox.apply_overrides(&overrides.sandbox)?;
	Ok(LoadedOptions {
		client,
		server,
		sandbox,
		keys,
	})
}
