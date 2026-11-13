//! The text of `pzr settings list`: the two layers, each in a section of its own.

use pz_options::LoadedOptions;
use pz_options::logic::listing::stock_options_text;
use pz_settings::catalog_text;

use crate::logic::registry::engine_registry;

/// The line between the two layers, so a reader sees which layer a setting belongs to.
const ENGINE_HEADING: &str = "Engine settings (ours; the stock has none of these; the settings file pzr-settings.toml and --set):\n";

/// Every setting a run can have, in two sections. First the stock's own options, from the three files they are read from, with their
/// current values (the client options, the server options, the sandbox variables; set with `--set option.NAME=VALUE`); then the engine's
/// settings: each switch with its kind, scope and value in each profile, each number with its starting value and range, each key action
/// with its default keys, and a line of what it does.
pub fn list_settings_text(stock: &LoadedOptions) -> Result<String, String> {
	let engine = catalog_text(&engine_registry()).map_err(|why| why.to_string())?;
	Ok(format!("{}\n{ENGINE_HEADING}{engine}", stock_options_text(stock)))
}
