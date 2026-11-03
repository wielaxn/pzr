//! The order in which Lua files of the game and of enabled mods run. spec: data.mods.layout.001 F1, F2, L2, L3.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use super::world::ModFolder;

/// The three passes' folders below `media/lua` (L1). The dedicated server runs shared, then server.
pub const SERVER_PASSES: [&str; 2] = ["shared", "server"];
const COMMON_FOLDER: &str = "common";

/// A Lua file that runs: the path key it is known by and the file that provides it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LuaRun {
    /// The lower-cased path below the folder it came from (`media/lua/shared/zzm.lua`).
    pub relative_path: String,
    pub file: PathBuf,
}

/// L2, L3: the files one pass runs, for the install's file list (already sorted, lower-cased relative paths with their
/// files) and the enabled mods in order. A relative path runs once, at the position where it first appears, with
/// the file the last provider gave.
pub fn lua_files_for_pass(
    install_files: &[(String, PathBuf)],
    enabled_mods: &[&ModFolder],
    pass: &str,
) -> Vec<LuaRun> {
    let mut order: Vec<String> = Vec::new();
    let mut provider: std::collections::HashMap<String, PathBuf> = std::collections::HashMap::new();
    for (relative, file) in install_files {
        order.push(relative.clone());
        provider.insert(relative.clone(), file.clone());
    }
    for folder in enabled_mods {
        let mut files = Vec::new();
        for sub in [COMMON_FOLDER, folder.version_folder.as_str()] {
            collect_lua(
                &folder.path.join(sub),
                &folder.path.join(sub).join("media/lua").join(pass),
                &mut files,
            );
        }
        files.sort_by_key(|(relative, _)| relative.to_ascii_lowercase());
        let mut listed = HashSet::new();
        for (relative, file) in files {
            provider.insert(relative.clone(), file);
            if listed.insert(relative.clone()) {
                order.push(relative);
            }
        }
    }
    let mut seen = HashSet::new();
    order
        .into_iter()
        .filter(|relative| seen.insert(relative.clone()))
        .filter_map(|relative| {
            provider.get(&relative).cloned().map(|file| LuaRun {
                relative_path: relative,
                file,
            })
        })
        .collect()
}

fn collect_lua(base: &Path, folder: &Path, found: &mut Vec<(String, PathBuf)>) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_lua(base, &path, found);
        } else if path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("lua"))
        {
            let relative = path.strip_prefix(base).unwrap_or(&path);
            found.push((
                relative.to_string_lossy().replace('\\', "/").to_lowercase(),
                path,
            ));
        }
    }
}
