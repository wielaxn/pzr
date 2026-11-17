//! Where the library's own module folder is in the repository.

use std::path::PathBuf;

/// The folder of the module `ui` in the repository: the files the tests and a development run load. A release carries the same folder as shipped
/// files (spec/mods/pzr-layout.md PM1.9).
pub fn bundled_module_folder() -> PathBuf {
	PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("lua").join("modules").join("ui")
}
