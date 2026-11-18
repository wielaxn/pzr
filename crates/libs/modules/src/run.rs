//! Runs the Lua files of a module list in a Lua VM, under the chunk names of the spec (spec/mods/pzr-layout.md PM2.7): `pzr/<namespace>/<path>`.
//! Every chunk runs with the global `pzr` and, as its own table, `pzr.<namespace>`. The file is read when it runs, so an edited file of a module
//! loaded from disk is what the next run (a hot reload) executes.

use std::fmt;

use pz_lua::{Lua, LuaError};

use crate::loader::LuaEntry;
use crate::manifest::NodeName;

/// Why a file did not run.
#[derive(Debug)]
pub enum RunError {
	Read { file: String, why: String },
	Lua { chunk: String, why: LuaError },
}

impl fmt::Display for RunError {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			RunError::Read { file, why } => write!(f, "{file}: {why}"),
			RunError::Lua { chunk, why } => write!(f, "{chunk}: {why}"),
		}
	}
}

impl std::error::Error for RunError {}

/// Makes the global `pzr` and the table of a module namespace.
fn prepare_tables(lua: &Lua, namespace: &str) -> Result<(), LuaError> {
	lua.exec("pzr = pzr or {}", "=pzr-global")?;
	lua.exec(
		&format!("pzr.{namespace} = pzr.{namespace} or {{}}"),
		"=pzr-namespace",
	)
}

/// Runs one file. A file of a module gets the module's table first.
pub fn run_entry(lua: &Lua, entry: &LuaEntry) -> Result<(), RunError> {
	if let NodeName::Module(namespace) = &entry.owner {
		prepare_tables(lua, namespace).map_err(|why| RunError::Lua {
			chunk: entry.chunk.clone(),
			why,
		})?;
	}
	let source = std::fs::read_to_string(&entry.file).map_err(|why| RunError::Read {
		file: entry.file.display().to_string(),
		why: why.to_string(),
	})?;
	lua.exec(&source, &format!("@{}", entry.chunk))
		.map_err(|why| RunError::Lua {
			chunk: entry.chunk.clone(),
			why,
		})
}

/// Runs the files in order; the first failure stops the run and says which file.
pub fn run_entries<'a>(
	lua: &Lua,
	entries: impl IntoIterator<Item = &'a LuaEntry>,
) -> Result<Vec<String>, RunError> {
	let mut ran = Vec::new();
	for entry in entries {
		run_entry(lua, entry)?;
		ran.push(entry.chunk.clone());
	}
	Ok(ran)
}
