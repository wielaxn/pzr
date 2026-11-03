//! Where the appearance files come from: the game's own folder, then each enabled mod's version folder and
//! `common/` folder. spec: data.clothing.outfits.001 L2, L4.
//!
//! A source is read through [`FileStore`] so that the readers work on a real install, on mod folders and on
//! invented files in memory alike. Paths are relative to the store's root, written with `/`.

use std::collections::HashMap;
use std::path::PathBuf;

/// The source id the base game's guids and files carry (`game-` prefix, G2).
pub const GAME_SOURCE_ID: &str = "game";
/// A mod's folder for this build and its folder shared by all builds (L2).
pub const MOD_VERSION_FOLDER: &str = "42";
pub const MOD_COMMON_FOLDER: &str = "common";

/// A folder of files that can be read by relative path.
pub trait FileStore {
    /// The text of the file at the path (invalid UTF-8 is replaced), or `None` when it is missing or unreadable.
    fn read(&self, path: &str) -> Option<String>;
}

/// A folder on disk.
#[derive(Debug, Clone)]
pub struct DiskFolder {
    pub root: PathBuf,
}

impl DiskFolder {
    pub fn new(root: impl Into<PathBuf>) -> DiskFolder {
        DiskFolder { root: root.into() }
    }
}

impl FileStore for DiskFolder {
    fn read(&self, path: &str) -> Option<String> {
        let bytes = std::fs::read(self.root.join(path)).ok()?;
        Some(String::from_utf8_lossy(&bytes).into_owned())
    }
}

/// Files held in memory, by exact relative path (tests and tools).
#[derive(Debug, Clone, Default)]
pub struct MemoryFolder {
    files: HashMap<String, String>,
}

impl MemoryFolder {
    pub fn new() -> MemoryFolder {
        MemoryFolder::default()
    }

    /// Adds a file; a later file at the same path replaces it.
    pub fn with(mut self, path: &str, text: &str) -> MemoryFolder {
        self.files.insert(path.to_owned(), text.to_owned());
        self
    }
}

impl FileStore for MemoryFolder {
    fn read(&self, path: &str) -> Option<String> {
        self.files.get(path).cloned()
    }
}

/// One place files come from: the base game, or one enabled mod.
pub struct AppearanceSource {
    /// `game` for the base game, the mod id for a mod (the prefix of its guids).
    pub id: String,
    /// Folders to try for a path, strongest first: for a mod the version folder, then `common/`.
    pub folders: Vec<Box<dyn FileStore>>,
}

impl AppearanceSource {
    /// The base game under an install root (the folder that holds `media/`).
    pub fn base_game(store: impl FileStore + 'static) -> AppearanceSource {
        AppearanceSource {
            id: GAME_SOURCE_ID.to_owned(),
            folders: vec![Box::new(store)],
        }
    }

    /// A mod with its version folder and its `common/` folder.
    pub fn mod_source(
        id: &str,
        version: impl FileStore + 'static,
        common: impl FileStore + 'static,
    ) -> AppearanceSource {
        AppearanceSource {
            id: id.to_owned(),
            folders: vec![Box::new(version), Box::new(common)],
        }
    }

    /// A mod folder on disk: `<mod>/42` and `<mod>/common` (L2).
    pub fn mod_folder(id: &str, folder: &std::path::Path) -> AppearanceSource {
        AppearanceSource::mod_source(
            id,
            DiskFolder::new(folder.join(MOD_VERSION_FOLDER)),
            DiskFolder::new(folder.join(MOD_COMMON_FOLDER)),
        )
    }

    /// L2: the first folder whose file at the path is present and accepted by `accept`; a version file that is
    /// missing or cannot be used lets the `common/` file be tried.
    pub fn first_accepted<T>(&self, path: &str, accept: impl Fn(&str) -> Option<T>) -> Option<T> {
        self.folders
            .iter()
            .filter_map(|folder| folder.read(path))
            .find_map(|text| accept(&text))
    }

    /// Every folder's file at the path, weakest folder first (the `common/` table before the version table, G2).
    pub fn all_texts_weakest_first(&self, path: &str) -> Vec<String> {
        self.folders
            .iter()
            .rev()
            .filter_map(|folder| folder.read(path))
            .collect()
    }

    /// The text of the strongest folder that has the path.
    pub fn read(&self, path: &str) -> Option<String> {
        self.folders.iter().find_map(|folder| folder.read(path))
    }
}

/// L4: the file at a path as the latest source that has one gives it (a mod's file replaces the game's file of
/// the same relative path).
pub fn read_latest(sources: &[AppearanceSource], path: &str) -> Option<String> {
    sources.iter().rev().find_map(|source| source.read(path))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mod_with(version: Option<&str>, common: Option<&str>) -> AppearanceSource {
        let mut version_folder = MemoryFolder::new();
        let mut common_folder = MemoryFolder::new();
        if let Some(text) = version {
            version_folder = version_folder.with("media/a.xml", text);
        }
        if let Some(text) = common {
            common_folder = common_folder.with("media/a.xml", text);
        }
        AppearanceSource::mod_source("M", version_folder, common_folder)
    }

    #[test]
    fn a_usable_version_file_hides_the_common_file() {
        let source = mod_with(Some("ok"), Some("other"));
        let got = source.first_accepted("media/a.xml", |t| Some(t.to_owned()));
        assert_eq!(got.as_deref(), Some("ok"));
    }

    #[test]
    fn an_unusable_or_missing_version_file_lets_the_common_file_be_used() {
        let accept = |t: &str| (t == "good").then(|| t.to_owned());
        let broken = mod_with(Some("bad"), Some("good"));
        assert_eq!(
            broken.first_accepted("media/a.xml", accept).as_deref(),
            Some("good")
        );
        let missing = mod_with(None, Some("good"));
        assert_eq!(
            missing.first_accepted("media/a.xml", accept).as_deref(),
            Some("good")
        );
        let neither = mod_with(None, None);
        assert_eq!(neither.first_accepted("media/a.xml", accept), None);
    }

    #[test]
    fn a_later_source_replaces_the_file_of_an_earlier_one() {
        let game = AppearanceSource::base_game(MemoryFolder::new().with("media/a.xml", "game"));
        let later = mod_with(Some("mod"), None);
        let sources = [game, later];
        assert_eq!(read_latest(&sources, "media/a.xml").as_deref(), Some("mod"));
        assert_eq!(
            read_latest(&sources[..1], "media/a.xml").as_deref(),
            Some("game")
        );
        assert_eq!(read_latest(&sources, "media/none.xml"), None);
    }
}
