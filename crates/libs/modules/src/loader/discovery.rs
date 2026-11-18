//! Finding the modules: a module is exactly a folder `modules/<namespace>/` of the data folder that holds a `module.toml` whose namespace equals
//! the folder name (spec/mods/pzr-layout.md PM1.8). Nothing else is a module: this function looks at the direct children of the one folder it is
//! given, so a `module.toml` inside a workshop mod, the install or anywhere else is never seen.

use std::path::{Path, PathBuf};

use crate::files::ModuleFiles;
use crate::lua_plan::{LuaPlan, plan_lua};
use crate::manifest::{Manifest, is_namespace, parse_manifest};
use crate::refusal::{Refusal, RefusalKind, Warning};

/// The manifest file of a module folder.
pub const MANIFEST_FILE: &str = "module.toml";

/// A module whose manifest was accepted.
#[derive(Clone, Debug)]
pub struct Module {
	pub manifest: Manifest,
	/// The warnings of the manifest text and of its patterns against the module's files.
	pub warnings: Vec<Warning>,
	pub files: ModuleFiles,
	pub lua: LuaPlan,
}

/// A folder found in `modules/`, with what reading it gave.
#[derive(Clone, Debug)]
pub struct Discovered {
	/// The folder's name.
	pub namespace: String,
	pub folder: PathBuf,
	pub module: Result<Module, Refusal>,
}

/// What `modules/` held.
#[derive(Clone, Debug, Default)]
pub struct Discovery {
	/// Every folder that looked like a module, by namespace.
	pub found: Vec<Discovered>,
	/// What was ignored and why, one line each (the loader logs them once at debug level).
	pub ignored: Vec<String>,
}

impl Discovery {
	pub fn get(&self, namespace: &str) -> Option<&Discovered> {
		self.found.iter().find(|d| d.namespace == namespace)
	}
}

/// Lists `modules_dir`. A folder whose name is not a namespace, a folder with no `module.toml` and a plain file are ignored.
pub fn discover(modules_dir: &Path) -> Discovery {
	let mut discovery = Discovery::default();
	let Ok(entries) = std::fs::read_dir(modules_dir) else {
		return discovery;
	};
	let mut entries: Vec<_> = entries.flatten().collect();
	entries.sort_by_key(|entry| entry.file_name());
	for entry in entries {
		let name = entry.file_name().to_string_lossy().into_owned();
		let path = entry.path();
		if !path.is_dir() {
			discovery
				.ignored
				.push(format!("modules/{name}: not a folder"));
		} else if !is_namespace(&name) {
			discovery
				.ignored
				.push(format!("modules/{name}: the name is not a namespace"));
		} else if !path.join(MANIFEST_FILE).is_file() {
			discovery
				.ignored
				.push(format!("modules/{name}: no {MANIFEST_FILE}"));
		} else {
			discovery.found.push(Discovered {
				module: load_module_folder(&path, &name),
				namespace: name,
				folder: path,
			});
		}
	}
	discovery
}

/// Reads one module folder from the disk: the manifest, the file listing and the Lua plan. This is also the hot reload of a module (spec PM1.9).
pub fn load_module_folder(folder: &Path, folder_name: &str) -> Result<Module, Refusal> {
	let text = std::fs::read_to_string(folder.join(MANIFEST_FILE))
		.map_err(|why| Refusal::new(RefusalKind::Unreadable, format!("{MANIFEST_FILE}: {why}")))?;
	let parsed = parse_manifest(&text, folder_name)?;
	let files = ModuleFiles::scan(folder);
	let planned = plan_lua(&parsed.manifest, &files);
	let mut warnings = parsed.warnings;
	warnings.extend(planned.warnings);
	Ok(Module {
		manifest: parsed.manifest,
		warnings,
		files,
		lua: planned.plan,
	})
}
