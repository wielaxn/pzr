//! The files the sandbox options are kept in: the user's presets (`Sandbox Presets/<name>.cfg`), the server's sandbox file (`Server/<name>_SandboxVars.lua`)
//! and the binary copy a saved world keeps (`map_sand.bin`). The formats are those of `pz-data-options` (spec/data/sandbox-options.md F2, F7, F8, F10); this
//! file carries values between the host's option set and that library's.

use std::fs;
use std::path::{Path, PathBuf};

use pz_data_options::SandboxOptions as FileOptions;
use pz_data_options::sandbox::files::is_valid_preset_name;

use super::options::{OptionKind, OptionSet, OptionValue};

/// The folders of the cache folder the files live in.
const PRESET_FOLDER: &str = "Sandbox Presets";
const PRESET_ENDING: &str = ".cfg";
const SERVER_FOLDER: &str = "Server";
const SERVER_SANDBOX_ENDING: &str = "_SandboxVars.lua";

/// The file of a user preset.
pub fn preset_file(
	cache: &Path,
	name: &str,
) -> PathBuf {
	cache.join(PRESET_FOLDER).join(format!("{name}{PRESET_ENDING}"))
}

/// The sandbox file of a server (the single-player game is the server named `servertest`).
pub fn server_sandbox_file(
	cache: &Path,
	server: &str,
) -> PathBuf {
	cache.join(SERVER_FOLDER).join(format!("{server}{SERVER_SANDBOX_ENDING}"))
}

/// Whether a preset name can name a file (F10).
pub fn valid_preset_name(name: &str) -> bool {
	is_valid_preset_name(name)
}

/// The library's options holding the values of `set`.
pub fn file_options_of(set: &OptionSet) -> FileOptions {
	let mut file = FileOptions::new();
	for at in 0..set.len() {
		let text = value_text(set.spec(at).kind, set.value(at));
		let _ = file.set_text(&set.spec(at).name, &text);
	}
	file
}

/// Gives every option of `set` the value `file` holds for it.
pub fn take_values_from(
	set: &mut OptionSet,
	file: &FileOptions,
) {
	for (name, text) in file.value_texts() {
		let Some(at) = set.find(&name) else {
			continue;
		};
		if let Some(value) = parse_value(set.spec(at).kind, &text) {
			set.set_value(at, value);
		}
	}
}

/// The text form of a value, as the library's setters read it.
fn value_text(
	kind: OptionKind,
	value: &OptionValue,
) -> String {
	match (kind, value) {
		(_, OptionValue::Flag(flag)) => flag.to_string(),
		(_, OptionValue::Text(text)) => text.clone(),
		(OptionKind::Choice | OptionKind::Whole, OptionValue::Number(number)) => {
			format!("{}", *number as i64)
		}
		(_, OptionValue::Number(number)) => format!("{number}"),
	}
}

fn parse_value(
	kind: OptionKind,
	text: &str,
) -> Option<OptionValue> {
	match kind {
		OptionKind::Boolean => Some(OptionValue::Flag(text == "true")),
		OptionKind::Text | OptionKind::Paragraph => Some(OptionValue::Text(text.to_owned())),
		_ => text.parse().ok().map(OptionValue::Number),
	}
}

// pzr:dev D670 a saved preset has no comment lines above its options (the stock writes each option's tooltip); the file reads the same
/// `savePresetFile(name)`: the options written as a preset; false for a name that cannot name a file or a file that cannot be written.
pub fn write_preset(
	cache: &Path,
	name: &str,
	set: &OptionSet,
) -> bool {
	if !valid_preset_name(name) {
		return false;
	}
	let text = file_options_of(set).to_saved_preset_text();
	let path = preset_file(cache, name);
	path.parent().is_some_and(|folder| fs::create_dir_all(folder).is_ok())
		&& fs::write(path, text).is_ok()
}

/// `loadPresetFile(name)`: the preset's values go over the options; false when the file is missing or cannot be read.
pub fn read_preset(
	cache: &Path,
	name: &str,
	set: &mut OptionSet,
) -> bool {
	let Ok(text) = fs::read_to_string(preset_file(cache, name)) else {
		return false;
	};
	let mut file = file_options_of(set);
	if !file.load_saved_preset(&text) {
		return false;
	}
	take_values_from(set, &file);
	true
}

/// `saveServerLuaFile(server)`: the options written as the server's sandbox file.
pub fn write_server_file(
	cache: &Path,
	server: &str,
	set: &OptionSet,
) -> bool {
	let path = server_sandbox_file(cache, server);
	let text = file_options_of(set).to_server_file_text();
	path.parent().is_some_and(|folder| fs::create_dir_all(folder).is_ok())
		&& fs::write(path, text).is_ok()
}

/// `loadServerLuaFile(server)`: the file's values go over the options; false when it is missing or is not a sandbox file.
pub fn read_server_file(
	cache: &Path,
	server: &str,
	set: &mut OptionSet,
) -> bool {
	let Ok(text) = fs::read_to_string(server_sandbox_file(cache, server)) else {
		return false;
	};
	let mut file = file_options_of(set);
	if file.load_server_file(&text).is_err() {
		return false;
	}
	take_values_from(set, &file);
	true
}

/// The bytes of a world's `map_sand.bin`: the options and the name of the preset they came from (F7).
pub fn save_bytes(
	set: &OptionSet,
	preset_name: &str,
) -> Vec<u8> {
	file_options_of(set).to_save_bytes(preset_name)
}

/// Reads a world's `map_sand.bin` over the options; the name of the preset it records, or none when the bytes are not a sandbox file.
pub fn load_save_bytes(
	set: &mut OptionSet,
	bytes: &[u8],
) -> Option<String> {
	let mut file = file_options_of(set);
	let preset = file.load_save_bytes(bytes).ok()?;
	take_values_from(set, &file);
	Some(preset)
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::support::options::OptionBook;

	fn book() -> OptionBook {
		let spec = |name: &str| {
			std::fs::read_to_string(
				Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../spec/data").join(name),
			)
			.expect("the option table")
		};
		OptionBook::from_tables(&spec("sandbox-options.tsv"), &spec("server-options.tsv"))
			.expect("a book")
	}

	fn changed(set: &mut OptionSet) {
		let at = set.find("Zombies").expect("an option");
		set.set_value(at, OptionValue::Number(2.0));
		let at = set.find("ZombieLore.Speed").expect("an option");
		set.set_value(at, OptionValue::Number(1.0));
		let at = set.find("StartMonth").expect("an option");
		set.set_value(at, OptionValue::Number(3.0));
	}

	fn scratch(name: &str) -> PathBuf {
		let folder = std::env::temp_dir().join(format!("pz-sandbox-files-{}-{name}", std::process::id()));
		let _ = fs::remove_dir_all(&folder);
		folder
	}

	#[test]
	fn a_saved_preset_comes_back_into_other_options() {
		let cache = scratch("preset");
		let mut set = crate::support::options::OptionStore::new(book()).sandbox;
		changed(&mut set);
		assert!(write_preset(&cache, "my preset", &set));
		let mut other = crate::support::options::OptionStore::new(book()).sandbox;
		assert!(read_preset(&cache, "my preset", &mut other));
		for name in ["Zombies", "ZombieLore.Speed", "StartMonth"] {
			let at = set.find(name).expect("an option");
			assert_eq!(other.value(at), set.value(at), "{name}");
		}
		assert!(!read_preset(&cache, "none", &mut other));
		assert!(!write_preset(&cache, "a/b", &set));
		let _ = fs::remove_dir_all(cache);
	}

	#[test]
	fn the_world_file_carries_the_values_and_the_preset_name() {
		let mut set = crate::support::options::OptionStore::new(book()).sandbox;
		changed(&mut set);
		let bytes = save_bytes(&set, "Custom");
		let mut other = crate::support::options::OptionStore::new(book()).sandbox;
		assert_eq!(load_save_bytes(&mut other, &bytes).as_deref(), Some("Custom"));
		let at = set.find("Zombies").expect("an option");
		assert_eq!(other.value(at), &OptionValue::Number(2.0));
	}

	#[test]
	fn the_server_file_round_trips() {
		let cache = scratch("server");
		let mut set = crate::support::options::OptionStore::new(book()).sandbox;
		changed(&mut set);
		assert!(write_server_file(&cache, "servertest", &set));
		let mut other = crate::support::options::OptionStore::new(book()).sandbox;
		assert!(read_server_file(&cache, "servertest", &mut other));
		let at = set.find("StartMonth").expect("an option");
		assert_eq!(other.value(at), &OptionValue::Number(3.0));
		let _ = fs::remove_dir_all(cache);
	}
}
