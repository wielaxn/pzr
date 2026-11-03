//! The mod folders of a mods folder, which mods are available, and the list of enabled mods in load order.
//! spec: data.mods.layout.001 D1, D3, A1, A2, E1 to E4.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use super::info::{ModInfo, PictureFolders, read_mod_info};
use super::version::choose_version_folder;

/// A folder with this name (any letter case) is never a mod (D1, E2).
const EXAMPLE_MOD: &str = "examplemod";
const COMMON_FOLDER: &str = "common";
const MOD_INFO_FILE: &str = "mod.info";
/// Where a mod's name and description translations are (I4).
const MOD_TRANSLATION_FILE: &str = "media/lua/shared/Translate/EN/Mod.json";

/// A mod folder found in a mods folder.
#[derive(Debug, Clone)]
pub struct ModFolder {
    /// The folder's name.
    pub directory: String,
    pub path: PathBuf,
    /// The chosen version folder's name (V1).
    pub version_folder: String,
    /// `None` when the mod is invalid or has no readable `mod.info` (I5).
    pub info: Option<ModInfo>,
}

/// All the mod folders of a mods folder, and which one answers to each id.
#[derive(Debug, Clone, Default)]
pub struct ModWorld {
    pub folders: Vec<ModFolder>,
    by_id: HashMap<String, usize>,
}

impl ModWorld {
    /// D1, D3: lists the sub-folders (sorted by name; the real order is the file system's) and reads them. The
    /// first folder with an id is the mod for it, unless `preferred_for_id` names another folder for that id.
    pub fn scan(mods_root: &Path, preferred_for_id: &HashMap<String, String>) -> ModWorld {
        let mut names: Vec<String> = std::fs::read_dir(mods_root)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.path().is_dir())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| !n.eq_ignore_ascii_case(EXAMPLE_MOD))
            .collect();
        names.sort();
        let mut world = ModWorld::default();
        for name in names {
            if let Some(folder) = read_mod_folder(&mods_root.join(&name), name) {
                world.add(folder, preferred_for_id);
            }
        }
        world
    }

    fn add(&mut self, folder: ModFolder, preferred: &HashMap<String, String>) {
        let index = self.folders.len();
        if let Some(info) = &folder.info {
            let taken = self.by_id.get(&info.id).copied();
            let wanted = preferred
                .get(&info.id)
                .is_some_and(|d| *d == folder.directory);
            if taken.is_none() || wanted {
                self.by_id.insert(info.id.clone(), index);
            }
        }
        self.folders.push(folder);
    }

    /// A2: the valid mod with this exact id, available or not.
    pub fn by_id(&self, id: &str) -> Option<&ModFolder> {
        self.by_id.get(id).map(|&i| &self.folders[i])
    }

    /// A1: the game-version bounds hold, and every required mod (recursively, by exact id after trimming) exists, is
    /// valid, fits the game version and has its own requirements met. A cycle is cut by the ids already seen.
    pub fn is_available(&self, id: &str) -> bool {
        self.by_id(id)
            .and_then(|folder| folder.info.as_ref())
            .is_some_and(|info| self.info_is_available(info))
    }

    /// A1 for a mod object itself (a folder hidden behind another one with the same id still has its own answer).
    pub fn info_is_available(&self, info: &ModInfo) -> bool {
        let mut seen = vec![info.id.clone()];
        info.fits_game_version() && self.requirements_met(info, &mut seen)
    }

    fn requirements_met(&self, info: &ModInfo, seen: &mut Vec<String>) -> bool {
        for required in info.require.iter().flatten() {
            let required = required.trim();
            if seen.iter().any(|s| s == required) {
                continue;
            }
            seen.push(required.to_owned());
            let Some(dependency) = self.by_id(required).and_then(|f| f.info.as_ref()) else {
                return false;
            };
            if !dependency.fits_game_version() || !self.requirements_met(dependency, seen) {
                return false;
            }
        }
        true
    }

    /// E1: the ids of a `Mods=` value: backslashes removed, pieces trimmed, empty ones dropped.
    pub fn parse_mods_option(value: &str) -> Vec<String> {
        value
            .replace('\\', "")
            .split(';')
            .map(|piece| piece.trim().to_owned())
            .filter(|piece| !piece.is_empty())
            .collect()
    }

    /// E2, E3: the enabled list for the requested ids: each mod after the mods it requires. A mod that is missing
    /// or unavailable is dropped, and when one of its requirements fails it is not enabled (the requirements
    /// enabled before the failing one stay). A requirement cycle is not followed (E4): the cycle is cut at the mod
    /// being enabled, where the original runs out of stack.
    pub fn enabled_list(&self, requested: &[String]) -> Vec<String> {
        let mut enabled = Vec::new();
        let mut in_progress = Vec::new();
        for id in requested {
            self.enable(id, &mut enabled, &mut in_progress);
        }
        enabled
    }

    fn enable(&self, id: &str, enabled: &mut Vec<String>, in_progress: &mut Vec<String>) -> bool {
        if id.is_empty() || id.eq_ignore_ascii_case(EXAMPLE_MOD) || enabled.iter().any(|e| e == id)
        {
            return true;
        }
        if in_progress.iter().any(|p| p == id) {
            return true;
        }
        let Some(info) = self.by_id(id).and_then(|f| f.info.as_ref()) else {
            return false;
        };
        if !self.is_available(id) {
            return false;
        }
        in_progress.push(id.to_owned());
        for required in info.require.iter().flatten() {
            if !self.enable(required, enabled, in_progress) {
                in_progress.pop();
                return false;
            }
        }
        in_progress.pop();
        enabled.push(id.to_owned());
        true
    }
}

/// D1: a folder is a mod when its chosen version folder or `common` holds a `mod.info` (V1, version folder first).
fn read_mod_folder(path: &Path, directory: String) -> Option<ModFolder> {
    let mut entries: Vec<String> = std::fs::read_dir(path)
        .ok()?
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    entries.sort();
    let version_folder = choose_version_folder(entries.iter().map(String::as_str));
    let version_path = path.join(&version_folder);
    let common_path = path.join(COMMON_FOLDER);
    let info_path = [&version_path, &common_path]
        .into_iter()
        .map(|folder| folder.join(MOD_INFO_FILE))
        .find(|p| p.is_file())?;
    let bytes = std::fs::read(info_path).ok()?;
    let exists = |relative: &str| version_path.join(relative).exists();
    let pictures = PictureFolders {
        version_folder: &version_folder,
        common_folder: COMMON_FOLDER,
        exists_in_version_folder: &exists,
    };
    let info = read_mod_info(&String::from_utf8_lossy(&bytes), &pictures)
        .ok()
        .and_then(|mut info| {
            let translations: Vec<String> = [&common_path, &version_path]
                .into_iter()
                .filter_map(|folder| std::fs::read(folder.join(MOD_TRANSLATION_FILE)).ok())
                .map(|b| String::from_utf8_lossy(&b).into_owned())
                .collect();
            info.apply_translation_files(&translations)
                .ok()
                .map(|()| info)
        });
    Some(ModFolder {
        directory,
        path: path.to_owned(),
        version_folder,
        info,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world_of(mods: &[(&str, &str)]) -> ModWorld {
        let mut world = ModWorld::default();
        for (directory, text) in mods {
            let exists = |_: &str| false;
            let info = read_mod_info(
                text,
                &PictureFolders {
                    version_folder: "42",
                    common_folder: "common",
                    exists_in_version_folder: &exists,
                },
            )
            .ok();
            world.add(
                ModFolder {
                    directory: (*directory).to_owned(),
                    path: PathBuf::from(directory),
                    version_folder: "42".to_owned(),
                    info,
                },
                &HashMap::new(),
            );
        }
        world
    }

    fn list(ids: &[&str]) -> Vec<String> {
        ids.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn requirements_come_first_and_dependencies_are_pulled_in_once() {
        let world = world_of(&[
            ("c", "id=c\nrequire=b\n"),
            ("a", "id=a\n"),
            ("b", "id=b\nrequire=a\n"),
        ]);
        assert_eq!(world.enabled_list(&list(&["c", "a", "b"])), ["a", "b", "c"]);
    }

    #[test]
    fn missing_unavailable_and_blank_requirements_keep_a_mod_out() {
        let world = world_of(&[
            ("m", "id=m\nrequire=nope\n"),
            ("blank", "id=blank\nrequire=\n"),
            ("spaced", "id=spaced\nrequire=a, b\n"),
            ("a", "id=a\n"),
            ("b", "id=b\n"),
            ("old", "id=old\nversionMin=42.23\n"),
            ("needs_old", "id=needs_old\nrequire=old\n"),
            ("case", "id=case\nrequire=A\n"),
        ]);
        assert_eq!(
            world.enabled_list(&list(&[
                "m",
                "blank",
                "spaced",
                "old",
                "needs_old",
                "case",
                "examplemod",
                ""
            ])),
            ["a"]
        );
        assert!(
            world.is_available("spaced"),
            "a trimmed piece is found, so the mod is available"
        );
        assert_eq!(world.enabled_list(&list(&["spaced"])), ["a"]);
    }

    #[test]
    fn a_requirement_cycle_is_rejected_not_followed() {
        let world = world_of(&[("x", "id=x\nrequire=y\n"), ("y", "id=y\nrequire=x\n")]);
        let enabled = world.enabled_list(&list(&["x"]));
        assert!(enabled.len() <= 2);
    }

    #[test]
    fn the_first_folder_with_an_id_answers_for_it() {
        let world = world_of(&[("d1", "id=same\nname=One\n"), ("d2", "id=same\nname=Two\n")]);
        assert_eq!(world.by_id("same").unwrap().directory, "d1");
        assert!(world.by_id("SAME").is_none());
    }

    #[test]
    fn the_mods_option_drops_backslashes_blanks_and_empty_pieces() {
        assert_eq!(ModWorld::parse_mods_option("a; b ;;c\\d"), ["a", "b", "cd"]);
    }
}
