//! Which script files are read and in what order (spec: data.scripts.order.001).

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::DataError;

/// The source id the game gives the base game's own scripts (rule 6; golden dump `getModID`).
pub const BASE_GAME_SOURCE_ID: &str = "pz-vanilla";

/// Folder prefix of a script's file name as the game reports it (golden dump `getFileName`).
const SCRIPT_FILE_NAME_PREFIX: &str = "media/scripts/";

/// Extension of script files (rule 1).
const SCRIPT_EXTENSION: &str = ".txt";

/// Files whose own name starts with this (lowercase) are read before the others of their list (rule 2).
const TEMPLATE_PREFIX: &str = "template_";

/// A mod's folder shared by all game versions, and its folder for this build (rule 5).
const MOD_COMMON_FOLDER: &str = "common";
const MOD_VERSION_FOLDER: &str = "42";

/// The script folders of one source: the base game's `media/scripts`, or one enabled mod's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptSource {
    /// `pz-vanilla` for the base game, the mod id otherwise.
    pub id: String,
    /// The `media/scripts` folders of this source, weakest first: a later folder's file wins at an equal path.
    pub scripts_roots: Vec<PathBuf>,
}

impl ScriptSource {
    /// The base game's scripts under an install root (the folder that holds `media/`).
    pub fn base_game(install_root: &Path) -> ScriptSource {
        ScriptSource {
            id: BASE_GAME_SOURCE_ID.to_owned(),
            scripts_roots: vec![install_root.join(SCRIPT_FILE_NAME_PREFIX)],
        }
    }

    /// A mod's scripts: `common/media/scripts` and `42/media/scripts` under the mod's folder, the version folder
    /// winning on an equal path (rule 5).
    pub fn mod_folder(id: &str, mod_folder: &Path) -> ScriptSource {
        let roots = [MOD_COMMON_FOLDER, MOD_VERSION_FOLDER]
            .iter()
            .map(|sub| mod_folder.join(sub).join(SCRIPT_FILE_NAME_PREFIX))
            .collect();
        ScriptSource {
            id: id.to_owned(),
            scripts_roots: roots,
        }
    }
}

/// The sources of a game run: the base game under `install_root`, then each enabled mod (id and folder) in order.
pub fn script_sources(install_root: &Path, mods: &[(String, PathBuf)]) -> Vec<ScriptSource> {
    let mut sources = vec![ScriptSource::base_game(install_root)];
    sources.extend(
        mods.iter()
            .map(|(id, folder)| ScriptSource::mod_folder(id, folder)),
    );
    sources
}

/// One script file in load order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptFile {
    /// Id of the source the file belongs to.
    pub source_id: String,
    /// Path below the source's `media/scripts`, with `/` separators, as the game reports it: as on disk, or in
    /// lowercase for a file that replaced an earlier source's file (rule 4).
    pub relative_path: String,
    /// Where the file is on disk.
    pub path: PathBuf,
}

impl ScriptFile {
    /// The file name the game reports for definitions read from this file: `media/scripts/<relative path>`.
    pub fn reported_name(&self) -> String {
        format!("{SCRIPT_FILE_NAME_PREFIX}{}", self.relative_path)
    }

    /// The relative path in lowercase: files at equal keys are the same file (rules 4 and 5).
    pub fn path_key(&self) -> String {
        self.relative_path.to_lowercase()
    }

    /// What files are sorted by (rule 2): template files first, then the lowercase path byte by byte.
    pub fn order_key(&self) -> (bool, String) {
        let key = self.path_key();
        let own_name = key.rsplit('/').next().unwrap_or(&key);
        (!own_name.starts_with(TEMPLATE_PREFIX), key)
    }
}

/// Every script file of the given sources in load order. `sources[0]` is the base game; the rest are mods in
/// the order they are enabled (rule 5).
///
/// Rules 2 to 4: base game files come first, sorted by [`ScriptFile::order_key`]; mod files follow, sorted the
/// same way across all mods. A mod file at a relative path that the base game also has (ignoring case) is read
/// instead of it, in its place; between mods, the mod enabled later wins.
pub fn ordered_script_files(sources: &[ScriptSource]) -> Result<Vec<ScriptFile>, DataError> {
    let Some((base, mods)) = sources.split_first() else {
        return Ok(Vec::new());
    };
    let mut base_files: Vec<ScriptFile> = files_of_source(base)?.into_values().collect();
    base_files.sort_by_cached_key(ScriptFile::order_key);
    let mut mod_files = latest_mod_file_per_path(mods)?;
    replace_base_files_in_place(&mut base_files, &mut mod_files);
    let mut ordered = base_files;
    let mut rest: Vec<ScriptFile> = mod_files.into_values().collect();
    rest.sort_by_cached_key(ScriptFile::order_key);
    ordered.extend(rest);
    Ok(ordered)
}

/// For each relative path used by any mod, the file of the last enabled mod that has it.
fn latest_mod_file_per_path(
    mods: &[ScriptSource],
) -> Result<HashMap<String, ScriptFile>, DataError> {
    let mut by_path = HashMap::new();
    // A mod without script folders (only tiles or textures, say) has no script files.
    for source in mods
        .iter()
        .filter(|m| m.scripts_roots.iter().any(|r| r.is_dir()))
    {
        by_path.extend(files_of_source(source)?);
    }
    Ok(by_path)
}

/// Rule 4: a mod file at a base game path is read instead of the base file, in the base file's place, and is
/// reported with the lowercase path.
fn replace_base_files_in_place(
    base_files: &mut [ScriptFile],
    mod_files: &mut HashMap<String, ScriptFile>,
) {
    for slot in base_files.iter_mut() {
        if let Some(mut replacement) = mod_files.remove(&slot.path_key()) {
            replacement.relative_path = replacement.path_key();
            *slot = replacement;
        }
    }
}

/// Every `.txt` file below a source's script folders, at any depth, by lowercase relative path; a later folder
/// wins at an equal path. Folders that do not exist are skipped, but at least one must exist.
fn files_of_source(source: &ScriptSource) -> Result<HashMap<String, ScriptFile>, DataError> {
    let mut found = HashMap::new();
    let mut any_root = false;
    for root in source.scripts_roots.iter().filter(|r| r.is_dir()) {
        any_root = true;
        for file in files_below(&source.id, root)? {
            found.insert(file.path_key(), file);
        }
    }
    if !any_root {
        let shown = source.scripts_roots.first().cloned().unwrap_or_default();
        return Err(DataError::MissingScriptRoot(shown));
    }
    Ok(found)
}

fn files_below(source_id: &str, root: &Path) -> Result<Vec<ScriptFile>, DataError> {
    let mut found = Vec::new();
    let mut folders = vec![root.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in read_folder(&folder)? {
            let path = entry.path();
            let is_folder = entry.file_type().is_ok_and(|t| t.is_dir());
            if is_folder {
                folders.push(path);
            } else if is_script_file_name(&path) {
                found.push(script_file(source_id, root, path));
            }
        }
    }
    Ok(found)
}

fn read_folder(folder: &Path) -> Result<Vec<std::fs::DirEntry>, DataError> {
    let io_error = |source| DataError::Io {
        path: folder.to_path_buf(),
        source,
    };
    std::fs::read_dir(folder)
        .map_err(io_error)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(io_error)
}

fn is_script_file_name(path: &Path) -> bool {
    path.file_name()
        .is_some_and(|name| name.to_string_lossy().ends_with(SCRIPT_EXTENSION))
}

fn script_file(source_id: &str, root: &Path, path: PathBuf) -> ScriptFile {
    let relative = path.strip_prefix(root).unwrap_or(&path);
    let relative_path = relative
        .components()
        .map(|c| c.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/");
    ScriptFile {
        source_id: source_id.to_owned(),
        relative_path,
        path,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn scratch_source(test: &str, id: &str, files: &[&str]) -> ScriptSource {
        let root = std::env::temp_dir()
            .join(format!("pz-data-files-{}-{test}", std::process::id()))
            .join(id);
        let _ = fs::remove_dir_all(&root);
        for file in files {
            let path = root.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "").unwrap();
        }
        ScriptSource {
            id: id.to_owned(),
            scripts_roots: vec![root],
        }
    }

    fn order(files: &[ScriptFile]) -> Vec<String> {
        files
            .iter()
            .map(|f| format!("{}:{}", f.source_id, f.relative_path))
            .collect()
    }

    #[test]
    fn files_sort_by_lowercase_path_with_slash_as_a_plain_character() {
        let base = scratch_source(
            "sort",
            "base",
            &["alpha.txt", "a/e.txt", "B.txt", "notes.md"],
        );
        let files = ordered_script_files(&[base]).unwrap();
        assert_eq!(
            order(&files),
            vec!["base:a/e.txt", "base:alpha.txt", "base:B.txt"]
        );
    }

    #[test]
    fn base_files_come_before_mod_files_and_mods_interleave_by_path() {
        let base = scratch_source("mods", "base", &["z.txt"]);
        let one = scratch_source("mods", "one", &["c.txt", "a.txt"]);
        let two = scratch_source("mods", "two", &["b.txt"]);
        let files = ordered_script_files(&[base, one, two]).unwrap();
        assert_eq!(
            order(&files),
            vec!["base:z.txt", "one:a.txt", "two:b.txt", "one:c.txt"]
        );
    }

    #[test]
    fn same_path_file_of_a_later_source_replaces_the_earlier_one() {
        let base = scratch_source("same", "base", &["items.txt", "x.txt"]);
        let one = scratch_source("same", "one", &["items.txt", "m.txt"]);
        let two = scratch_source("same", "two", &["m.txt"]);
        let files = ordered_script_files(&[base, one, two]).unwrap();
        assert_eq!(
            order(&files),
            vec!["one:items.txt", "base:x.txt", "two:m.txt"]
        );
        assert_eq!(files[0].reported_name(), "media/scripts/items.txt");
    }

    #[test]
    fn template_files_come_first_in_each_list() {
        let base = scratch_source("tmpl", "base", &["a.txt", "z/template_x.txt"]);
        let one = scratch_source("tmpl", "one", &["b.txt", "Template_m.txt"]);
        let files = ordered_script_files(&[base, one]).unwrap();
        assert_eq!(
            order(&files),
            vec![
                "base:z/template_x.txt",
                "base:a.txt",
                "one:Template_m.txt",
                "one:b.txt"
            ]
        );
    }

    #[test]
    fn replacement_ignores_case_and_reports_the_lowercase_path() {
        let base = scratch_source("case", "base", &["gen/items.txt", "z.txt"]);
        let one = scratch_source("case", "one", &["aaa.txt", "Gen/Items.txt"]);
        let files = ordered_script_files(&[base, one]).unwrap();
        assert_eq!(
            order(&files),
            vec!["one:gen/items.txt", "base:z.txt", "one:aaa.txt"]
        );
    }

    #[test]
    fn version_folder_wins_over_common_folder_of_the_same_mod() {
        let base = scratch_source("layout", "base", &["b.txt"]);
        let folder =
            std::env::temp_dir().join(format!("pz-data-files-{}-layout-mod", std::process::id()));
        for (sub, name) in [
            ("common", "same.txt"),
            ("common", "c.txt"),
            ("42", "same.txt"),
        ] {
            let path = folder.join(sub).join("media/scripts").join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, sub).unwrap();
        }
        let files = ordered_script_files(&[base, ScriptSource::mod_folder("m", &folder)]).unwrap();
        assert_eq!(order(&files), vec!["base:b.txt", "m:c.txt", "m:same.txt"]);
        assert_eq!(fs::read_to_string(&files[2].path).unwrap(), "42");
    }

    #[test]
    fn missing_scripts_folder_is_an_error() {
        let source = ScriptSource {
            id: "gone".to_owned(),
            scripts_roots: vec![std::env::temp_dir().join("pz-data-no-such-folder-xyz")],
        };
        assert!(ordered_script_files(&[source]).is_err());
    }
}
