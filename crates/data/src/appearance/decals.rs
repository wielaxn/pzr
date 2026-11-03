//! Decal groups and decal files. spec: data.clothing.decals.001 D1 to D5.

use super::merge::{append_all, merge_into};
use super::reading::{children_named, int_field, last_text, text_list};
use super::text_order::equal_ignoring_case;
use crate::xml::{Element, parse_xml};

/// Where the decal groups are, below a source's root.
pub const DECAL_GROUPS_PATH: &str = "media/clothing/clothingDecals.xml";
const DECAL_GROUPS_ROOT: &str = "clothingDecals";
const DECAL_FILE_ROOT: &str = "clothingDecal";
/// Folder of the decal files (D1).
pub const DECAL_FOLDER: &str = "media/clothing/clothingDecals/";
/// Expanding groups that name each other in a ring would not end; the expansion stops at this depth.
const MOST_GROUP_DEPTH: usize = 32;

/// D1: one group: its own decal names and the names of the groups it includes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecalGroup {
    pub name: String,
    pub decals: Vec<String>,
    pub groups: Vec<String>,
}

/// The decal groups after merging.
#[derive(Debug, Clone, Default)]
pub struct DecalGroups {
    groups: Vec<DecalGroup>,
}

/// D1: the groups of one decal groups file; `None` when the text is not such a file (X7).
pub fn read_decal_groups(text: &str) -> Option<Vec<DecalGroup>> {
    let root = parse_xml(text).ok()?;
    if root.tag != DECAL_GROUPS_ROOT {
        return None;
    }
    Some(children_named(&root, "group").map(read_group).collect())
}

fn read_group(element: &Element) -> DecalGroup {
    DecalGroup {
        name: last_text(element, "name").unwrap_or_default().to_owned(),
        decals: text_list(element, "decal"),
        groups: text_list(element, "group"),
    }
}

impl DecalGroups {
    /// The game's own groups, kept as written.
    pub fn add_game_groups(&mut self, groups: Vec<DecalGroup>) {
        append_all(&mut self.groups, groups);
    }

    /// L3: a mod's groups replace the group of the same name (ignoring case) or are appended.
    pub fn add_mod_groups(&mut self, groups: Vec<DecalGroup>) {
        merge_into(&mut self.groups, groups, |existing, incoming| {
            equal_ignoring_case(&existing.name, &incoming.name)
        });
    }

    pub fn groups(&self) -> &[DecalGroup] {
        &self.groups
    }

    /// D2: the decals of a group: its own first, then the expansion of each group it names, in order. An unknown
    /// name adds nothing; repeats and blank names are kept.
    pub fn expand(&self, group_name: &str) -> Vec<String> {
        let mut decals = Vec::new();
        self.expand_into(group_name, 0, &mut decals);
        decals
    }

    fn expand_into(&self, group_name: &str, depth: usize, decals: &mut Vec<String>) {
        if depth >= MOST_GROUP_DEPTH {
            return;
        }
        let Some(group) = self
            .groups
            .iter()
            .find(|group| equal_ignoring_case(&group.name, group_name))
        else {
            return;
        };
        decals.extend(group.decals.iter().cloned());
        for included in &group.groups {
            self.expand_into(included, depth + 1, decals);
        }
    }
}

/// D5: the rectangle of the body texture a decal is painted into, and the image it paints.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecalFile {
    pub texture: String,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl DecalFile {
    /// D5: reads a decal file; `None` when it cannot be read (X7).
    pub fn read(text: &str) -> Option<DecalFile> {
        let root = parse_xml(text).ok()?;
        if root.tag != DECAL_FILE_ROOT {
            return None;
        }
        Some(DecalFile {
            texture: last_text(&root, "texture").unwrap_or_default().to_owned(),
            x: int_field(&root, "x", 0),
            y: int_field(&root, "y", 0),
            width: int_field(&root, "width", 0),
            height: int_field(&root, "height", 0),
        })
    }

    /// D5: usable when the texture is not blank, `x` and `y` are not negative, and `width` and `height` are above 0.
    pub fn is_usable(&self) -> bool {
        !self.texture.trim().is_empty()
            && self.x >= 0
            && self.y >= 0
            && self.width > 0
            && self.height > 0
    }
}

/// The path of the file of a decal name (D1).
pub fn decal_file_path(decal: &str) -> String {
    format!("{DECAL_FOLDER}{decal}.xml")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn groups(xml: &str) -> Vec<DecalGroup> {
        read_decal_groups(xml).unwrap()
    }

    #[test]
    fn a_group_expands_its_own_decals_first_then_its_groups_in_order() {
        let mut all = DecalGroups::default();
        all.add_game_groups(groups(
            "<clothingDecals>\
             <group><name>Sub</name><decal>S1</decal><decal>S2</decal></group>\
             <group><name>Top</name><group>sub</group><decal>T1</decal><group>Missing</group><decal>T1</decal><decal/></group>\
             </clothingDecals>",
        ));
        assert_eq!(all.expand("top"), ["T1", "T1", "", "S1", "S2"]);
        assert_eq!(all.expand("Missing"), Vec::<String>::new());
        assert_eq!(all.expand(""), Vec::<String>::new());
    }

    #[test]
    fn a_mod_group_replaces_the_game_group_of_the_same_name_and_later_ones_collapse() {
        let mut all = DecalGroups::default();
        all.add_game_groups(groups(
            "<clothingDecals><group><name>Spiffo</name><decal>A</decal></group></clothingDecals>",
        ));
        all.add_mod_groups(groups(
            "<clothingDecals><group><name>SPIFFO</name><decal>B</decal></group>\
             <group><name>New</name><decal>C</decal></group><group><name>new</name><decal>D</decal></group></clothingDecals>",
        ));
        let names: Vec<&str> = all.groups().iter().map(|g| g.name.as_str()).collect();
        assert_eq!(names, ["SPIFFO", "new"]);
        assert_eq!(all.expand("spiffo"), ["B"]);
    }

    #[test]
    fn groups_that_name_each_other_stop_expanding() {
        let mut all = DecalGroups::default();
        all.add_game_groups(groups(
            "<clothingDecals><group><name>A</name><decal>x</decal><group>B</group></group>\
             <group><name>B</name><group>A</group></group></clothingDecals>",
        ));
        let decals = all.expand("A");
        assert!(!decals.is_empty() && decals.len() <= MOST_GROUP_DEPTH);
    }

    #[test]
    fn files_with_another_root_or_broken_text_are_not_decal_files() {
        assert!(read_decal_groups("<clothingdecals/>").is_none());
        assert!(read_decal_groups("<clothingDecals><group>").is_none());
        assert!(DecalFile::read("").is_none());
    }

    #[test]
    fn a_decal_file_is_usable_with_a_texture_and_a_positive_rectangle() {
        let read = |xml: &str| DecalFile::read(xml).unwrap().is_usable();
        assert!(read(
            "<clothingDecal><texture>t</texture><x>102</x><y>118</y><width>52</width><height>52</height></clothingDecal>"
        ));
        assert!(read(
            "<clothingDecal><texture>t</texture><x>0</x><y>0</y><width>1</width><height>1</height></clothingDecal>"
        ));
        assert!(!read(
            "<clothingDecal><texture> </texture><x>1</x><y>1</y><width>1</width><height>1</height></clothingDecal>"
        ));
        assert!(!read(
            "<clothingDecal><texture>t</texture><x>-1</x><y>1</y><width>1</width><height>1</height></clothingDecal>"
        ));
        assert!(!read(
            "<clothingDecal><texture>t</texture><x>1</x><y>1</y><width>0</width><height>1</height></clothingDecal>"
        ));
        assert!(!read(
            "<clothingDecal><texture>t</texture><x>1</x><y>1</y><width>2</width><height>abc</height></clothingDecal>"
        ));
    }
}
