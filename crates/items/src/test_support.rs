//! Helpers for tests that load invented item scripts.

use pz_data::items::{ItemLoad, ItemReader};
use pz_data::script::ScriptFile;

/// Loads one invented base-game file.
pub fn one(text: &str) -> ItemLoad {
    let file = ScriptFile {
        source_id: "pz-vanilla".to_owned(),
        relative_path: "t.txt".to_owned(),
        path: "t.txt".into(),
    };
    let mut reader = ItemReader::default();
    reader.read_file(&file, text);
    reader.finish()
}
