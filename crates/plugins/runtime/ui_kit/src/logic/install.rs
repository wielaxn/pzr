//! Runs a module's Lua files in a client's VM, in the order its manifest lists them, under the chunk names `pzr/<namespace>/<file>`.

use std::path::{Path, PathBuf};

use pz_lua::{Lua, LuaError};
use pz_lua_classes::support::client::pzr_font::install_builtin_font_handles;

use super::manifest::read_manifest;

/// The folder inside a module that holds its Lua; the chunk names leave it out (`lua/theme.lua` is the chunk `pzr/ui/theme.lua`).
const LUA_FOLDER_PREFIX: &str = "lua/";

/// Why a module did not load.
#[derive(Debug)]
pub enum KitError {
	/// The manifest or a file could not be read.
	Read(String),
	/// A file did not compile or raised while it ran.
	Lua(LuaError),
}

impl std::fmt::Display for KitError {
	fn fmt(
		&self,
		f: &mut std::fmt::Formatter<'_>,
	) -> std::fmt::Result {
		match self {
			KitError::Read(why) => write!(f, "{why}"),
			KitError::Lua(why) => write!(f, "{why}"),
		}
	}
}

impl std::error::Error for KitError {}

impl From<LuaError> for KitError {
	fn from(why: LuaError) -> KitError {
		KitError::Lua(why)
	}
}

/// What a load ran.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadedModule {
	pub namespace: String,
	/// The chunk names of the files, in the order they ran.
	pub chunks: Vec<String>,
}

/// The chunk name of a module file.
fn chunk_name(
	namespace: &str,
	file: &str,
) -> String {
	let inside = file.strip_prefix(LUA_FOLDER_PREFIX).unwrap_or(file);
	format!("@pzr/{namespace}/{inside}")
}

/// Registers what the library needs of the client (the handles of the built-in font), makes the global `pzr` when it is not there and runs the
/// module's client files from `folder`. A file that is missing, does not compile or raises stops the load.
pub fn install(
	lua: &Lua,
	folder: &Path,
) -> Result<LoadedModule, KitError> {
	let manifest = read_manifest(folder).map_err(KitError::Read)?;
	install_builtin_font_handles(lua)?;
	lua.exec("pzr = pzr or {}", "=pzr-global")?;
	let mut chunks = Vec::new();
	for file in &manifest.client_files {
		let source = read_file(&folder.join(file))?;
		let name = chunk_name(&manifest.namespace, file);
		lua.exec(&source, &name)?;
		chunks.push(name);
	}
	Ok(LoadedModule {
		namespace: manifest.namespace,
		chunks,
	})
}

fn read_file(path: &PathBuf) -> Result<String, KitError> {
	std::fs::read_to_string(path)
		.map_err(|why| KitError::Read(format!("{}: {why}", path.display())))
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_chunk_name_leaves_the_lua_folder_out() {
		assert_eq!(chunk_name("ui", "lua/theme.lua"), "@pzr/ui/theme.lua");
		assert_eq!(chunk_name("ui", "data/x.lua"), "@pzr/ui/data/x.lua");
	}
}
