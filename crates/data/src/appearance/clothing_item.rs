//! Clothing item files: what a worn item looks like (models, textures, flags, the decal group, the items worn
//! with it) and whether the file could be read. spec: data.clothing.items.001 I1 to I8.

use super::reading::{
    bool_field, children_named, last_text, read_int, text_list, with_forward_slashes,
};
use crate::xml::Element;

/// The root element of a clothing item file (X1, X7).
pub const CLOTHING_ITEM_ROOT: &str = "clothingItem";
/// I1: where the body masks of an item are, when the file does not say.
pub const DEFAULT_MASKS_FOLDER: &str = "media/textures/Body/Masks";
/// I4: hat categories with a meaning of their own.
const BEARD_ONLY_CATEGORY: &str = "nobeard";
const HAIR_AND_BEARD_CATEGORY: &str = "nohairnobeard";
const HAIR_WORD: &str = "hair";
/// I6: mask values that hide the torso (the whole torso, the chest, the waist).
pub const TORSO_MASK: i32 = 1;
pub const CHEST_MASK: i32 = 12;
pub const WAIST_MASK: i32 = 13;

/// I5: whether the file was read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetState {
    Ready,
    Failure,
}

impl AssetState {
    /// The text Lua prints for the state.
    pub fn text(self) -> &'static str {
        match self {
            AssetState::Ready => "READY",
            AssetState::Failure => "FAILURE",
        }
    }
}

/// A clothing item file read into its fields.
#[derive(Debug, Clone, PartialEq)]
pub struct ClothingItemAsset {
    /// The file name as the guid table spells it (G4).
    pub name: String,
    /// The table's guid with its source prefix (G3).
    pub guid: String,
    pub state: AssetState,
    pub male_model: Option<String>,
    pub female_model: Option<String>,
    pub alt_male_model: Option<String>,
    pub alt_female_model: Option<String>,
    pub is_static: bool,
    pub base_textures: Vec<String>,
    pub texture_choices: Vec<String>,
    pub attach_bone: Option<String>,
    pub masks: Vec<i32>,
    pub masks_folder: Option<String>,
    pub underlay_masks_folder: Option<String>,
    pub allow_random_hue: bool,
    pub allow_random_tint: bool,
    pub decal_group: Option<String>,
    pub shader: Option<String>,
    pub hat_category: Option<String>,
    pub spawn_with: Vec<String>,
}

impl ClothingItemAsset {
    /// I5: an asset for a file that is missing or cannot be read: not ready, every list empty, every value none.
    pub fn failed(name: &str, guid: &str) -> ClothingItemAsset {
        ClothingItemAsset {
            name: name.to_owned(),
            guid: guid.to_owned(),
            state: AssetState::Failure,
            male_model: None,
            female_model: None,
            alt_male_model: None,
            alt_female_model: None,
            is_static: false,
            base_textures: Vec::new(),
            texture_choices: Vec::new(),
            attach_bone: None,
            masks: Vec::new(),
            masks_folder: None,
            underlay_masks_folder: None,
            allow_random_hue: false,
            allow_random_tint: false,
            decal_group: None,
            shader: None,
            hat_category: None,
            spawn_with: Vec::new(),
        }
    }

    /// I1, I2, X7: reads the root of a clothing item file; a root with another tag fails like a missing file.
    pub fn from_root(name: &str, guid: &str, root: &Element) -> ClothingItemAsset {
        if root.tag != CLOTHING_ITEM_ROOT {
            return ClothingItemAsset::failed(name, guid);
        }
        let slashed = |tag: &str| last_text(root, tag).map(with_forward_slashes);
        ClothingItemAsset {
            name: name.to_owned(),
            guid: guid.to_owned(),
            state: AssetState::Ready,
            male_model: slashed("m_MaleModel"),
            female_model: slashed("m_FemaleModel"),
            alt_male_model: slashed("m_AltMaleModel"),
            alt_female_model: slashed("m_AltFemaleModel"),
            is_static: bool_field(root, "m_Static", false),
            base_textures: slashed_list(root, "m_BaseTextures"),
            texture_choices: slashed_list(root, "textureChoices"),
            attach_bone: last_text(root, "m_AttachBone").map(str::to_owned),
            masks: children_named(root, "m_Masks")
                .map(|mask| read_int(&mask.text))
                .collect(),
            masks_folder: Some(folder_field(root, "m_MasksFolder")),
            underlay_masks_folder: Some(folder_field(root, "m_UnderlayMasksFolder")),
            allow_random_hue: bool_field(root, "m_AllowRandomHue", false),
            allow_random_tint: bool_field(root, "m_AllowRandomTint", false),
            decal_group: last_text(root, "m_DecalGroup").map(str::to_owned),
            shader: last_text(root, "m_Shader").map(str::to_owned),
            hat_category: last_text(root, "m_HatCategory").map(str::to_owned),
            spawn_with: slashed_list(root, "m_SpawnWith"),
        }
    }

    pub fn is_ready(&self) -> bool {
        self.state == AssetState::Ready
    }

    /// I3: both the male and the female model are present and not blank.
    pub fn has_model(&self) -> bool {
        let usable =
            |model: &Option<String>| model.as_deref().is_some_and(|m| !m.trim().is_empty());
        usable(&self.male_model) && usable(&self.female_model)
    }

    /// I4: the category is not blank and is not exactly `nobeard`.
    pub fn is_hat(&self) -> bool {
        self.non_blank_category()
            .is_some_and(|category| category != BEARD_ONLY_CATEGORY)
    }

    /// I4: the category is not blank and is `nohairnobeard` or does not contain `hair`.
    pub fn is_mask(&self) -> bool {
        self.non_blank_category().is_some_and(|category| {
            category == HAIR_AND_BEARD_CATEGORY || !category.contains(HAIR_WORD)
        })
    }

    fn non_blank_category(&self) -> Option<&str> {
        self.hat_category
            .as_deref()
            .filter(|category| !category.trim().is_empty())
    }

    /// I6: whether the item hides the torso (the whole torso, the chest or the waist).
    pub fn hides_torso(&self) -> bool {
        self.masks
            .iter()
            .any(|mask| [TORSO_MASK, CHEST_MASK, WAIST_MASK].contains(mask))
    }

    /// The decal group name when it is not blank (D4).
    pub fn decal_group_name(&self) -> Option<&str> {
        self.decal_group
            .as_deref()
            .filter(|group| !group.trim().is_empty())
    }

    /// I8: the text Lua prints for an asset.
    pub fn display_text(&self) -> String {
        format!("ClothingItem{{ Name:{}, GUID:{}}}", self.name, self.guid)
    }
}

fn slashed_list(root: &Element, tag: &str) -> Vec<String> {
    text_list(root, tag)
        .iter()
        .map(|text| with_forward_slashes(text))
        .collect()
}

fn folder_field(root: &Element, tag: &str) -> String {
    last_text(root, tag).map_or_else(|| DEFAULT_MASKS_FOLDER.to_owned(), with_forward_slashes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::xml::parse_xml;

    fn asset(xml: &str) -> ClothingItemAsset {
        ClothingItemAsset::from_root("Name", "game-g", &parse_xml(xml).unwrap())
    }

    #[test]
    fn every_field_is_read_with_its_default_and_backslashes_become_slashes() {
        let full = asset(
            "<clothingItem><m_MaleModel>Zz\\Dir\\m</m_MaleModel><m_FemaleModel>f</m_FemaleModel>\
             <m_BaseTextures>t\\one</m_BaseTextures><m_BaseTextures>t\\two</m_BaseTextures>\
             <textureChoices>c\\1</textureChoices><m_SpawnWith>x\\y</m_SpawnWith><m_Masks>5</m_Masks><m_Masks>abc</m_Masks>\
             <m_AllowRandomHue>true</m_AllowRandomHue><m_AllowRandomTint>1</m_AllowRandomTint>\
             <m_DecalGroup>Grp</m_DecalGroup><m_HatCategory>Group01</m_HatCategory></clothingItem>",
        );
        assert_eq!(full.male_model.as_deref(), Some("Zz/Dir/m"));
        assert_eq!(full.base_textures, ["t/one", "t/two"]);
        assert_eq!(full.texture_choices, ["c/1"]);
        assert_eq!(full.spawn_with, ["x/y"]);
        assert_eq!(full.masks, [5, 0]);
        assert!(full.allow_random_hue && full.allow_random_tint && full.has_model());
        assert_eq!(full.decal_group.as_deref(), Some("Grp"));
        let minimal = asset("<clothingItem/>");
        assert_eq!(minimal.male_model, None);
        assert!(!minimal.has_model() && !minimal.is_hat() && !minimal.is_mask());
        assert_eq!(minimal.masks_folder.as_deref(), Some(DEFAULT_MASKS_FOLDER));
        assert!(minimal.is_ready());
    }

    #[test]
    fn blank_models_do_not_count_as_a_model_and_an_empty_element_is_an_empty_text() {
        let blank =
            asset("<clothingItem><m_MaleModel>  </m_MaleModel><m_FemaleModel/></clothingItem>");
        assert!(!blank.has_model());
        assert_eq!(blank.female_model.as_deref(), Some(""));
        assert_eq!(blank.alt_female_model, None);
    }

    #[test]
    fn hat_and_mask_follow_the_category_text_case_sensitively() {
        let category = |c: &str| {
            asset(&format!(
                "<clothingItem><m_HatCategory>{c}</m_HatCategory></clothingItem>"
            ))
        };
        let flags = |c: &str| (category(c).is_hat(), category(c).is_mask());
        assert_eq!(flags(""), (false, false));
        assert_eq!(flags("  "), (false, false));
        assert_eq!(flags("nobeard"), (false, true));
        assert_eq!(flags("NoBeard"), (true, true));
        assert_eq!(flags("nohair"), (true, false));
        assert_eq!(flags("NOHAIR"), (true, true));
        assert_eq!(flags("nohairnobeard"), (true, true));
        assert_eq!(flags("hairy"), (true, false));
        assert_eq!(flags("Group01"), (true, true));
    }

    #[test]
    fn a_wrong_root_and_a_missing_file_give_a_failed_asset() {
        let wrong = ClothingItemAsset::from_root(
            "N",
            "g",
            &parse_xml("<clothingitem><m_MaleModel>x</m_MaleModel></clothingitem>").unwrap(),
        );
        assert!(!wrong.is_ready() && wrong.male_model.is_none());
        assert_eq!(wrong.state.text(), "FAILURE");
        assert_eq!(wrong.display_text(), "ClothingItem{ Name:N, GUID:g}");
    }

    #[test]
    fn masks_one_twelve_and_thirteen_hide_the_torso() {
        let masked = |m: &str| {
            asset(&format!(
                "<clothingItem><m_Masks>{m}</m_Masks></clothingItem>"
            ))
            .hides_torso()
        };
        assert!(masked("1") && masked("12") && masked("13"));
        assert!(!masked("0") && !masked("14") && !masked("11"));
    }
}
