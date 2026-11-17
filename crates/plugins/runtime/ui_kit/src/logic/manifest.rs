//! The manifest of a module: its namespace and the Lua files it runs on a client, in order (spec/mods/pzr-layout.md PM2.7). Only the parts the
//! loader needs are read; the full manifest belongs to the module system.

use std::path::Path;

/// The manifest file of a module folder.
pub const MANIFEST_FILE: &str = "module.toml";

/// What the loader reads of `module.toml`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleManifest {
	/// The namespace; the same as the folder's name.
	pub namespace: String,
	/// The client Lua files, relative to the module folder, in the order they run.
	pub client_files: Vec<String>,
}

/// Reads the manifest of a module folder.
pub fn read_manifest(folder: &Path) -> Result<ModuleManifest, String> {
	let path = folder.join(MANIFEST_FILE);
	let text =
		std::fs::read_to_string(&path).map_err(|why| format!("{}: {why}", path.display()))?;
	parse_manifest(&text).map_err(|why| format!("{}: {why}", path.display()))
}

fn parse_manifest(text: &str) -> Result<ModuleManifest, String> {
	let table: toml::Table = text.parse().map_err(|why: toml::de::Error| why.to_string())?;
	let namespace = table
		.get("namespace")
		.and_then(toml::Value::as_str)
		.ok_or("the manifest has no `namespace`")?;
	let files = table
		.get("lua")
		.and_then(toml::Value::as_table)
		.and_then(|lua| lua.get("client"))
		.and_then(toml::Value::as_array)
		.ok_or("the manifest has no `[lua] client` list")?;
	let client_files = files
		.iter()
		.map(|file| file.as_str().map(str::to_owned).ok_or("a `[lua] client` entry is not text"))
		.collect::<Result<Vec<_>, _>>()?;
	Ok(ModuleManifest {
		namespace: namespace.to_owned(),
		client_files,
	})
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_namespace_and_the_client_files_are_read_in_order() {
		let manifest = parse_manifest(
			"namespace = \"ui\"\nversion = \"0.1.0\"\n[lua]\nclient = [\"lua/a.lua\", \"lua/b.lua\"]\n",
		)
		.expect("a manifest");
		assert_eq!(manifest.namespace, "ui");
		assert_eq!(manifest.client_files, ["lua/a.lua", "lua/b.lua"]);
	}

	#[test]
	fn a_manifest_without_a_file_list_is_refused() {
		assert!(parse_manifest("namespace = \"ui\"\n").is_err());
	}
}
