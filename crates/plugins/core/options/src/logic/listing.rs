//! The stock options as text for people, for `pzr settings list` of the client and the server: each file with where it is read from, then every option with
//! its value and whether that is the stock's default.

use pz_data_options::OptionSet;

use crate::logic::load::LoadedOptions;
use crate::logic::stock_names::StockFile;

/// The listing of the three files of stock options.
pub fn stock_options_text(loaded: &LoadedOptions) -> String {
	let mut text = String::new();
	text.push_str(&client_section(loaded));
	text.push_str(&option_set_section(
		StockFile::ServerIni,
		loaded.server.path().map(|path| path.display().to_string()),
		loaded.server.options(),
		"--set option.server.NAME=VALUE",
	));
	text.push_str(&option_set_section(
		StockFile::SandboxVars,
		loaded.sandbox.path().map(|path| path.display().to_string()),
		loaded.sandbox.options(),
		"--set option.sandbox.NAME=VALUE",
	));
	text
}

fn client_section(loaded: &LoadedOptions) -> String {
	let store = &loaded.client;
	let mut text = header(
		StockFile::ClientOptions,
		store.path().map(|path| path.display().to_string()),
		"--set option.NAME=VALUE",
	);
	let defaults = pz_data_options::ClientOptions::new();
	for def in store.options().defs() {
		let value = store.value(&def.name).unwrap_or_default();
		let changed = defaults.value(&def.name) != Some(value);
		text.push_str(&row(&def.name, value, changed));
	}
	text
}

fn option_set_section(
	file: StockFile,
	path: Option<String>,
	options: &OptionSet,
	how_to_set: &str,
) -> String {
	let mut text = header(file, path, how_to_set);
	for (def, value) in options.defs().iter().zip(options.values()) {
		let value_text = value.text();
		text.push_str(&row(&def.name, &value_text, def.default.text() != value_text));
	}
	text
}

fn header(
	file: StockFile,
	path: Option<String>,
	how_to_set: &str,
) -> String {
	let read_from = path.map_or_else(
		|| "no file (the stock's defaults)".to_owned(),
		|path| format!("read from {path}"),
	);
	format!(
		"Stock options, {}: {read_from}; this run only: {how_to_set}. Columns: name, value.\n",
		file.file_name()
	)
}

fn row(
	name: &str,
	value: &str,
	differs_from_default: bool,
) -> String {
	let mark = if differs_from_default {
		"  (not the default)"
	} else {
		""
	};
	format!("  {name}  {value}{mark}\n")
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::logic::load::load_options;
	use crate::logic::overrides::parse_option_overrides;
	use crate::types::option_files::OptionFiles;

	#[test]
	fn each_file_has_a_section_and_a_changed_value_is_marked() {
		let overrides = parse_option_overrides(&["option.toggleToRun=true"]).expect("pairs");
		let loaded = load_options(&OptionFiles::NONE, &overrides).expect("options");
		let text = stock_options_text(&loaded);
		assert!(text.contains("Stock options, options.ini: no file"));
		assert!(text.contains("Stock options, servertest.ini:"));
		assert!(text.contains("Stock options, servertest_SandboxVars.lua:"));
		assert!(text.contains("  toggleToRun  true  (not the default)"));
		assert!(text.contains("  toggleToSprint  true\n"));
	}
}
