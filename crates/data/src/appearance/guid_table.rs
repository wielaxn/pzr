//! The file guid table: which clothing item file each guid names, merged across the game and its mods.
//! spec: data.clothing.outfits.001 G1 to G4; item-derived-properties D19.
//!
//! A guid is a string; both lookups ignore case; when a guid or a path occurs twice, the later pair wins.

use std::collections::HashMap;

use super::files::AppearanceSource;
use super::reading::{children_named, last_text};
use crate::xml::parse_xml;

/// Where a table is, below a source's root (G2).
pub const GUID_TABLE_PATH: &str = "media/fileGuidTable.xml";
const TABLE_ROOT: &str = "fileGuidTable";
const ENTRY_TAG: &str = "files";
const PATH_TAG: &str = "path";
const GUID_TAG: &str = "guid";
/// Joins a source's id and a guid written in its files (G2).
const PREFIX_SEPARATOR: char = '-';

/// Folder and extension of a clothing item file (G4).
pub const CLOTHING_ITEM_FOLDER: &str = "media/clothing/clothingItems/";
pub const CLOTHING_ITEM_EXTENSION: &str = ".xml";

/// One pair of the table: a guid (with its source prefix) and the path of the file it names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuidPair {
    pub guid: String,
    pub path: String,
}

/// The merged table of every source.
#[derive(Debug, Clone, Default)]
pub struct GuidTable {
    pairs: Vec<GuidPair>,
    /// Lowercase guid to the index of its latest pair.
    by_guid: HashMap<String, usize>,
    /// Lowercase path to the index of its latest pair.
    by_path: HashMap<String, usize>,
}

impl GuidTable {
    /// G2, G3: reads every source's tables (a mod's `common/` table first, then its version table) and merges
    /// them in source order, prefixing every guid with its source's id.
    pub fn from_sources(sources: &[AppearanceSource]) -> GuidTable {
        let mut table = GuidTable::default();
        for source in sources {
            for text in source.all_texts_weakest_first(GUID_TABLE_PATH) {
                for (guid, path) in read_table_text(&text) {
                    table.add(&with_source_prefix(&source.id, &guid), &path);
                }
            }
        }
        table
    }

    /// Adds a pair; it wins over earlier pairs with the same guid (for the guid lookup) or the same path (for
    /// the path lookup), ignoring case (G3).
    pub fn add(&mut self, guid: &str, path: &str) {
        let index = self.pairs.len();
        self.pairs.push(GuidPair {
            guid: guid.to_owned(),
            path: path.to_owned(),
        });
        self.by_guid.insert(guid.to_lowercase(), index);
        self.by_path.insert(path.to_lowercase(), index);
    }

    /// G1, G3: the path a guid names (the latest pair of that guid).
    pub fn path_of_guid(&self, guid: &str) -> Option<&str> {
        let index = *self.by_guid.get(&guid.to_lowercase())?;
        Some(self.pairs[index].path.as_str())
    }

    /// G3: the guid of a path (the latest pair of that path), as the table spells it.
    pub fn guid_of_path(&self, path: &str) -> Option<&str> {
        let index = *self.by_path.get(&path.to_lowercase())?;
        Some(self.pairs[index].guid.as_str())
    }

    /// G4: the guid of the clothing item file an item script's `ClothingItem` text names.
    pub fn guid_of_clothing_item(&self, clothing_item: &str) -> Option<&str> {
        self.guid_of_path(&clothing_item_path(clothing_item))
    }

    /// Every distinct guid (compared ignoring case) in the order of its latest pair.
    pub fn latest_guids(&self) -> impl Iterator<Item = &GuidPair> {
        self.pairs
            .iter()
            .enumerate()
            .filter(|(index, pair)| self.by_guid.get(&pair.guid.to_lowercase()) == Some(index))
            .map(|(_, pair)| pair)
    }

    /// How many pairs were added.
    pub fn len(&self) -> usize {
        self.pairs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.pairs.is_empty()
    }
}

/// G4: `media/clothing/clothingItems/<text>.xml`.
pub fn clothing_item_path(clothing_item: &str) -> String {
    format!("{CLOTHING_ITEM_FOLDER}{clothing_item}{CLOTHING_ITEM_EXTENSION}")
}

/// G2: `<source id>-<guid>`.
pub fn with_source_prefix(source_id: &str, guid: &str) -> String {
    format!("{source_id}{PREFIX_SEPARATOR}{guid}")
}

/// The file name (without the folder and the extension) a path ends in, as the table spells it (G4).
pub fn asset_name_of_path(path: &str) -> String {
    let file = path.rsplit('/').next().unwrap_or(path);
    let lower = file.to_lowercase();
    match lower.ends_with(CLOTHING_ITEM_EXTENSION) {
        true => file[..file.len() - CLOTHING_ITEM_EXTENSION.len()].to_owned(),
        false => file.to_owned(),
    }
}

/// The pairs of one table file; a file that is not a table, or an entry without a path or a guid, adds nothing.
fn read_table_text(text: &str) -> Vec<(String, String)> {
    let Ok(root) = parse_xml(text) else {
        return Vec::new();
    };
    if root.tag != TABLE_ROOT {
        return Vec::new();
    }
    children_named(&root, ENTRY_TAG)
        .filter_map(|entry| {
            let path = last_text(entry, PATH_TAG)?;
            let guid = last_text(entry, GUID_TAG)?;
            Some((guid.to_owned(), path.to_owned()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::appearance::files::{AppearanceSource, MemoryFolder};

    fn table_xml(pairs: &[(&str, &str)]) -> String {
        let entries: String = pairs
            .iter()
            .map(|(path, guid)| format!("<files><path>{path}</path><guid>{guid}</guid></files>"))
            .collect();
        format!("<fileGuidTable>{entries}</fileGuidTable>")
    }

    fn game(pairs: &[(&str, &str)]) -> AppearanceSource {
        AppearanceSource::base_game(MemoryFolder::new().with(GUID_TABLE_PATH, &table_xml(pairs)))
    }

    #[test]
    fn guids_get_their_source_prefix_and_lookups_ignore_case() {
        let sources = [game(&[("media/clothing/clothingItems/Hat.xml", "AbC")])];
        let table = GuidTable::from_sources(&sources);
        assert_eq!(
            table.path_of_guid("GAME-abc"),
            Some("media/clothing/clothingItems/Hat.xml")
        );
        assert_eq!(table.path_of_guid("abc"), None);
        assert_eq!(table.path_of_guid(" game-abc "), None);
        assert_eq!(table.guid_of_clothing_item("hat"), Some("game-AbC"));
    }

    #[test]
    fn the_later_pair_wins_for_a_repeated_guid_and_for_a_repeated_path() {
        let mod_table = MemoryFolder::new().with(
            GUID_TABLE_PATH,
            &table_xml(&[
                ("media/clothing/clothingItems/Hat.xml", "new"),
                ("media/clothing/clothingItems/Other.xml", "shared"),
                ("media/clothing/clothingItems/Third.xml", "shared"),
            ]),
        );
        let sources = [
            game(&[("media/clothing/clothingItems/Hat.xml", "old")]),
            AppearanceSource::mod_source("M", mod_table, MemoryFolder::new()),
        ];
        let table = GuidTable::from_sources(&sources);
        assert_eq!(table.guid_of_clothing_item("Hat"), Some("M-new"));
        assert_eq!(
            table.path_of_guid("game-old"),
            Some("media/clothing/clothingItems/Hat.xml")
        );
        assert_eq!(
            table.path_of_guid("M-shared"),
            Some("media/clothing/clothingItems/Third.xml")
        );
        let distinct: Vec<&str> = table.latest_guids().map(|p| p.guid.as_str()).collect();
        assert_eq!(distinct, ["game-old", "M-new", "M-shared"]);
    }

    #[test]
    fn a_mods_common_table_is_read_before_its_version_table() {
        let version = MemoryFolder::new().with(GUID_TABLE_PATH, &table_xml(&[("p.xml", "g")]));
        let common = MemoryFolder::new().with(GUID_TABLE_PATH, &table_xml(&[("q.xml", "g")]));
        let table = GuidTable::from_sources(&[AppearanceSource::mod_source("M", version, common)]);
        assert_eq!(table.path_of_guid("M-g"), Some("p.xml"));
    }

    #[test]
    fn broken_tables_and_incomplete_entries_add_nothing() {
        let broken = MemoryFolder::new().with(GUID_TABLE_PATH, "<fileGuidTable><files><path>x");
        let wrong_root = MemoryFolder::new().with(
            GUID_TABLE_PATH,
            "<other><files><path>p</path><guid>g</guid></files></other>",
        );
        let half = MemoryFolder::new().with(
            GUID_TABLE_PATH,
            "<fileGuidTable><files><path>p</path></files></fileGuidTable>",
        );
        for folder in [broken, wrong_root, half] {
            let table = GuidTable::from_sources(&[AppearanceSource::base_game(folder)]);
            assert!(table.is_empty());
        }
    }

    #[test]
    fn the_asset_name_is_the_file_name_as_written() {
        assert_eq!(
            asset_name_of_path("media/clothing/clothingItems/ZzCaseFile.xml"),
            "ZzCaseFile"
        );
        assert_eq!(asset_name_of_path("odd/NoExtension"), "NoExtension");
    }
}
