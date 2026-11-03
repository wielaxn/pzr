//! Outfit definitions: which clothing an outfit names, with what chance, and the lists of both sexes.
//! spec: data.clothing.outfits.001 O1, O2, O12, L3.

use super::guid_table::with_source_prefix;
use super::merge::{append_all, merge_into};
use super::reading::{bool_field, children_named, last_text, read_float, text_list};
use super::text_order::{equal_ignoring_case, sorted_utf16};
use crate::xml::Element;

/// Where the outfits are, below a source's root (F1).
pub const OUTFITS_PATH: &str = "media/clothing/clothing.xml";
/// The root element of the outfit file (X7).
pub const OUTFITS_ROOT: &str = "outfitManager";
const FEMALE_OUTFIT_TAG: &str = "m_FemaleOutfits";
const MALE_OUTFIT_TAG: &str = "m_MaleOutfits";
/// O1: the name of an outfit that gives none.
pub const DEFAULT_OUTFIT_NAME: &str = "Outfit";
/// O2: the chance of a reference that gives none.
const DEFAULT_PROBABILITY: f64 = 1.0;

/// O2: a reference to a clothing item: the chance to wear it, its guid (with the source prefix, G2) and the
/// alternatives that may be worn instead.
#[derive(Debug, Clone, PartialEq)]
pub struct OutfitItemRef {
    pub probability: f64,
    pub guid: Option<String>,
    pub sub_items: Vec<OutfitItemRef>,
}

/// O1: one outfit.
#[derive(Debug, Clone, PartialEq)]
pub struct Outfit {
    pub name: String,
    pub top: bool,
    pub pants: bool,
    pub allow_pants_hue: bool,
    pub allow_pants_tint: bool,
    pub allow_top_tint: bool,
    pub allow_tshirt_decal: bool,
    pub top_textures: Vec<String>,
    pub pants_textures: Vec<String>,
    pub items: Vec<OutfitItemRef>,
}

/// An outfit file's outfits, female and male.
#[derive(Debug, Clone, Default)]
pub struct OutfitFile {
    pub female: Vec<Outfit>,
    pub male: Vec<Outfit>,
}

impl OutfitFile {
    /// O1: reads the outfit elements of a resolved outfit file root (X8); guids get the source's prefix.
    pub fn read(root: &Element, source_id: &str) -> OutfitFile {
        let read_all = |tag: &str| {
            children_named(root, tag)
                .map(|element| Outfit::read(element, source_id))
                .collect()
        };
        OutfitFile {
            female: read_all(FEMALE_OUTFIT_TAG),
            male: read_all(MALE_OUTFIT_TAG),
        }
    }
}

impl Outfit {
    fn read(element: &Element, source_id: &str) -> Outfit {
        Outfit {
            name: last_text(element, "m_Name")
                .map_or_else(|| DEFAULT_OUTFIT_NAME.to_owned(), str::to_owned),
            top: bool_field(element, "m_Top", true),
            pants: bool_field(element, "m_Pants", true),
            allow_pants_hue: bool_field(element, "m_AllowPantsHue", true),
            allow_pants_tint: bool_field(element, "m_AllowPantsTint", false),
            allow_top_tint: bool_field(element, "m_AllowTopTint", true),
            allow_tshirt_decal: bool_field(element, "m_AllowTShirtDecal", true),
            top_textures: text_list(element, "m_TopTextures"),
            pants_textures: text_list(element, "m_PantsTextures"),
            items: children_named(element, "m_items")
                .map(|item| read_item_ref(item, source_id))
                .collect(),
        }
    }
}

fn read_item_ref(element: &Element, source_id: &str) -> OutfitItemRef {
    OutfitItemRef {
        probability: last_text(element, "probability").map_or(DEFAULT_PROBABILITY, read_float),
        guid: last_text(element, "itemGUID").map(|guid| with_source_prefix(source_id, guid)),
        sub_items: children_named(element, "subItems")
            .map(|sub| read_item_ref(sub, source_id))
            .collect(),
    }
}

/// The outfits of both sexes after merging.
#[derive(Debug, Clone, Default)]
pub struct Outfits {
    pub female: Vec<Outfit>,
    pub male: Vec<Outfit>,
}

impl Outfits {
    /// The game's own outfits, kept as written.
    pub fn add_game_outfits(&mut self, file: OutfitFile) {
        append_all(&mut self.female, file.female);
        append_all(&mut self.male, file.male);
    }

    /// L3: a mod's outfits replace the outfit of the same name (ignoring case) in their list, or are appended.
    pub fn add_mod_outfits(&mut self, file: OutfitFile) {
        let same_name = |existing: &Outfit, incoming: &Outfit| {
            equal_ignoring_case(&existing.name, &incoming.name)
        };
        merge_into(&mut self.female, file.female, same_name);
        merge_into(&mut self.male, file.male, same_name);
    }

    fn list(&self, female: bool) -> &[Outfit] {
        if female { &self.female } else { &self.male }
    }

    /// O6: the first outfit of the sex's list with the name, ignoring case.
    pub fn find(&self, name: &str, female: bool) -> Option<&Outfit> {
        self.list(female)
            .iter()
            .find(|outfit| equal_ignoring_case(&outfit.name, name))
    }

    /// O12: `getAllOutfits`: the names of the sex's list sorted in UTF-16 order, duplicates kept.
    pub fn sorted_names(&self, female: bool) -> Vec<String> {
        sorted_utf16(self.list(female).iter().map(|o| o.name.clone()).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::xml::parse_xml;

    fn file(xml: &str, source: &str) -> OutfitFile {
        OutfitFile::read(&parse_xml(xml).unwrap(), source)
    }

    #[test]
    fn an_outfit_has_defaults_and_references_get_the_source_prefix() {
        let read = file(
            "<outfitManager><m_MaleOutfits><m_items><itemGUID>G1</itemGUID>\
             <subItems><itemGUID>G2</itemGUID><subItems><itemGUID>G3</itemGUID></subItems></subItems>\
             <probability>0.25</probability></m_items></m_MaleOutfits><m_FemaleOutfits><m_Top>false</m_Top></m_FemaleOutfits></outfitManager>",
            "ModA",
        );
        let outfit = &read.male[0];
        assert_eq!(outfit.name, DEFAULT_OUTFIT_NAME);
        assert!(
            outfit.top
                && outfit.pants
                && outfit.allow_pants_hue
                && outfit.allow_top_tint
                && outfit.allow_tshirt_decal
        );
        assert!(!outfit.allow_pants_tint);
        let reference = &outfit.items[0];
        assert_eq!(reference.guid.as_deref(), Some("ModA-G1"));
        assert_eq!(reference.probability, 0.25);
        assert_eq!(reference.sub_items[0].guid.as_deref(), Some("ModA-G2"));
        assert_eq!(
            reference.sub_items[0].sub_items[0].guid.as_deref(),
            Some("ModA-G3")
        );
        assert_eq!(reference.sub_items[0].probability, 1.0);
        assert!(!read.female[0].top);
    }

    #[test]
    fn the_probability_of_unreadable_text_is_zero_and_a_missing_one_is_one() {
        let read = file(
            "<outfitManager><m_MaleOutfits><m_items><itemGUID>A</itemGUID><probability>abc</probability></m_items>\
             <m_items><itemGUID>B</itemGUID></m_items><m_items><itemGUID>C</itemGUID><probability>NaN</probability></m_items></m_MaleOutfits></outfitManager>",
            "game",
        );
        let probabilities: Vec<f64> = read.male[0].items.iter().map(|i| i.probability).collect();
        assert_eq!(probabilities[0], 0.0);
        assert_eq!(probabilities[1], 1.0);
        assert!(probabilities[2].is_nan());
    }

    #[test]
    fn mod_outfits_replace_by_name_in_their_own_list_and_the_lists_sort_in_utf16_order() {
        let mut outfits = Outfits::default();
        outfits.add_game_outfits(file(
            "<outfitManager><m_MaleOutfits><m_Name>Police</m_Name></m_MaleOutfits><m_MaleOutfits><m_Name>agent</m_Name></m_MaleOutfits>\
             <m_FemaleOutfits><m_Name>Police</m_Name></m_FemaleOutfits></outfitManager>",
            "game",
        ));
        outfits.add_mod_outfits(file(
            "<outfitManager><m_MaleOutfits><m_Name>police</m_Name><m_Top>false</m_Top></m_MaleOutfits>\
             <m_MaleOutfits><m_Name>Zed</m_Name></m_MaleOutfits><m_MaleOutfits><m_Name>ZED</m_Name></m_MaleOutfits></outfitManager>",
            "M",
        ));
        assert_eq!(outfits.sorted_names(false), ["ZED", "agent", "police"]);
        assert_eq!(outfits.sorted_names(true), ["Police"]);
        assert!(!outfits.find("POLICE", false).unwrap().top);
        assert!(outfits.find("POLICE", true).unwrap().top);
        assert!(outfits.find("", false).is_none());
        assert!(outfits.find("  ", false).is_none());
    }
}
