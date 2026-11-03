//! Helpers for tests that load invented scripts.

use crate::script::ScriptFile;
use crate::{LoadedScripts, load_script_texts};

/// A script file of a source, for tests.
pub fn file(source: &str, path: &str) -> ScriptFile {
    ScriptFile {
        source_id: source.to_owned(),
        relative_path: path.to_owned(),
        path: path.into(),
    }
}

/// Loads invented base-game files in the given order.
pub fn load(files: &[(&str, &str)]) -> LoadedScripts {
    let texts: Vec<(ScriptFile, String)> = files
        .iter()
        .map(|(path, text)| (file("pz-vanilla", path), (*text).to_owned()))
        .collect();
    load_script_texts(&texts)
}
