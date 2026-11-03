//! All the appearance files of a game run, read and merged: the guid table, clothing item assets, decal groups,
//! hair, beard and voice styles and outfits. spec: data.clothing.outfits.001 L1 to L4, G1 to G4.
//!
//! The base game's file is read first, then each enabled mod's file for that kind in mod order, from its version
//! folder, else from `common/`.

use std::collections::HashMap;

use super::beard::{BEARD_STYLES_PATH, BeardStyles, read_beard_styles_file};
use super::clothing_item::ClothingItemAsset;
use super::decals::{
    DECAL_GROUPS_PATH, DecalFile, DecalGroups, decal_file_path, read_decal_groups,
};
use super::files::{AppearanceSource, GAME_SOURCE_ID, read_latest};
use super::guid_table::{GuidPair, GuidTable, asset_name_of_path};
use super::hair::{HAIR_STYLES_PATH, HairStyles, read_hair_styles_file};
use super::outfits::{OUTFITS_PATH, OUTFITS_ROOT, OutfitFile, Outfits};
use super::voice::{VOICE_STYLES_PATH, VoiceStyles, read_voice_styles_file};
use super::xml_binding::{Search, XmlBinder};

/// The base game's own entries are kept as written; a mod's are merged into them (L3).
fn is_game(source: &AppearanceSource) -> bool {
    source.id == GAME_SOURCE_ID
}

/// Everything read from the appearance files.
#[derive(Debug, Clone, Default)]
pub struct AppearanceData {
    pub guids: GuidTable,
    /// Assets by lowercase guid (G1).
    assets: HashMap<String, ClothingItemAsset>,
    pub decals: DecalGroups,
    pub hair: HairStyles,
    pub beards: BeardStyles,
    pub voices: VoiceStyles,
    pub outfits: Outfits,
}

impl AppearanceData {
    /// Reads every file kind from the sources (the base game first, then the mods in order).
    pub fn load(sources: &[AppearanceSource]) -> AppearanceData {
        let guids = GuidTable::from_sources(sources);
        let mut data = AppearanceData {
            assets: read_assets(sources, &guids),
            guids,
            ..AppearanceData::default()
        };
        data.read_decal_groups(sources);
        data.read_beard_styles(sources);
        data.read_hair_styles(sources);
        data.read_outfits(sources);
        data.read_voice_styles(sources);
        data
    }

    fn read_decal_groups(&mut self, sources: &[AppearanceSource]) {
        for source in sources {
            let Some(groups) = source.first_accepted(DECAL_GROUPS_PATH, read_decal_groups) else {
                continue;
            };
            match is_game(source) {
                true => self.decals.add_game_groups(groups),
                false => self.decals.add_mod_groups(groups),
            }
        }
    }

    fn read_beard_styles(&mut self, sources: &[AppearanceSource]) {
        for source in sources {
            let Some(styles) = source.first_accepted(BEARD_STYLES_PATH, read_beard_styles_file)
            else {
                continue;
            };
            match is_game(source) {
                true => self.beards.add_game_styles(styles),
                false => self.beards.add_mod_styles(styles),
            }
        }
    }

    fn read_hair_styles(&mut self, sources: &[AppearanceSource]) {
        for source in sources {
            let Some(styles) = source.first_accepted(HAIR_STYLES_PATH, read_hair_styles_file)
            else {
                continue;
            };
            match is_game(source) {
                true => self.hair.add_game_styles(styles),
                false => self.hair.add_mod_styles(styles),
            }
        }
    }

    fn read_voice_styles(&mut self, sources: &[AppearanceSource]) {
        for source in sources {
            let Some(styles) = source.first_accepted(VOICE_STYLES_PATH, read_voice_styles_file)
            else {
                continue;
            };
            match is_game(source) {
                true => self.voices.add_game_styles(styles),
                false => self.voices.add_mod_styles(styles),
            }
        }
    }

    /// The outfit files are read through the shared XML loader, so `x_include` and `x_extends` apply (X8).
    fn read_outfits(&mut self, sources: &[AppearanceSource]) {
        let binder = XmlBinder {
            sources,
            guids: &self.guids,
        };
        let files: Vec<(bool, OutfitFile)> = sources
            .iter()
            .enumerate()
            .filter_map(|(index, source)| {
                read_outfit_file(&binder, index).map(|file| (is_game(source), file))
            })
            .collect();
        for (from_game, file) in files {
            match from_game {
                true => self.outfits.add_game_outfits(file),
                false => self.outfits.add_mod_outfits(file),
            }
        }
    }

    /// G1: the asset of a guid, ignoring case.
    pub fn asset_of_guid(&self, guid: &str) -> Option<&ClothingItemAsset> {
        self.assets.get(&guid.to_lowercase())
    }

    /// G4: the asset an item script's `ClothingItem` text names.
    pub fn asset_of_clothing_item(&self, clothing_item: &str) -> Option<&ClothingItemAsset> {
        let guid = self.guids.guid_of_clothing_item(clothing_item)?;
        self.asset_of_guid(guid)
    }

    /// Every asset, by guid in the table's order.
    pub fn assets(&self) -> impl Iterator<Item = &ClothingItemAsset> {
        self.guids
            .latest_guids()
            .filter_map(|pair| self.asset_of_guid(&pair.guid))
    }

    /// D3: `getAllDecalNamesForItem` for an asset: the expansion of its decal group (nothing for a blank group).
    pub fn decal_names_for(&self, asset: &ClothingItemAsset) -> Vec<String> {
        match asset.decal_group_name() {
            Some(group) => self.decals.expand(group),
            None => Vec::new(),
        }
    }
}

/// X7, L2: the outfit file of one source: the version folder's file, else the `common/` file, when it can be
/// bound and has the right root.
fn read_outfit_file(binder: &XmlBinder<'_>, index: usize) -> Option<OutfitFile> {
    let source = binder.sources.get(index)?;
    (0..source.folders.len()).find_map(|folder| {
        source.folders[folder].read(OUTFITS_PATH)?;
        let root = binder.read(OUTFITS_PATH, Search::Folder(index, folder))?;
        (root.tag == OUTFITS_ROOT).then(|| OutfitFile::read(&root, &source.id))
    })
}

/// G1 to G4: reads the file of every guid of the table (the latest pair of each) into an asset.
fn read_assets(
    sources: &[AppearanceSource],
    guids: &GuidTable,
) -> HashMap<String, ClothingItemAsset> {
    let binder = XmlBinder { sources, guids };
    guids
        .latest_guids()
        .map(|pair| (pair.guid.to_lowercase(), read_asset(&binder, pair)))
        .collect()
}

fn read_asset(binder: &XmlBinder<'_>, pair: &GuidPair) -> ClothingItemAsset {
    let name = asset_name_of_path(&pair.path);
    match binder.read(&pair.path, Search::Latest) {
        Some(root) => ClothingItemAsset::from_root(&name, &pair.guid, &root),
        None => ClothingItemAsset::failed(&name, &pair.guid),
    }
}

/// D5: the decal file of a name, from the latest source that has one; `None` when it is missing or unreadable.
pub fn read_decal_file(sources: &[AppearanceSource], decal: &str) -> Option<DecalFile> {
    read_latest(sources, &decal_file_path(decal)).and_then(|text| DecalFile::read(&text))
}
