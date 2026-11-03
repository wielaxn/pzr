//! The shared XML loader of the outfit file and the clothing item files, with the root attributes `x_include`
//! and `x_extends`. spec: data.clothing.outfits.001 X7, X8; anim-sets X1 to X4.
//!
//! A root with `x_include` takes the child elements of the other file's root first (when that root has the same
//! tag). A root with `x_extends` is resolved against the extended file: child elements are matched by tag and
//! position (or `x_name`) and the child's replace the parent's. The extended value is a relative path or a guid.

use super::files::{AppearanceSource, read_latest};
use super::guid_table::GuidTable;
use crate::animsets::resolve_against;
use crate::xml::{Element, parse_xml};

const INCLUDE_ATTRIBUTE: &str = "x_include";
const EXTENDS_ATTRIBUTE: &str = "x_extends";
/// Longest `x_extends` chain followed, so a loop of files cannot run for ever.
const MOST_EXTENDS_STEPS: usize = 64;

/// Which files a path is looked up in.
#[derive(Debug, Clone, Copy)]
pub enum Search {
    /// The file of the latest source that has one (clothing item files, L4).
    Latest,
    /// The given folder of the given source (source index, folder index) first, then the source's other folders,
    /// then the latest source that has one.
    Folder(usize, usize),
}

/// Reads XML files from the sources and resolves their inclusion and extension.
pub struct XmlBinder<'a> {
    pub sources: &'a [AppearanceSource],
    pub guids: &'a GuidTable,
}

impl XmlBinder<'_> {
    /// X7: the root of the file at the path with `x_include` and `x_extends` resolved; `None` when the file is
    /// missing or is not well-formed XML. The caller checks the root's tag.
    pub fn read(&self, path: &str, search: Search) -> Option<Element> {
        self.resolve(path, search, 0)
    }

    fn resolve(&self, path: &str, search: Search, steps: usize) -> Option<Element> {
        let mut root = self.read_raw(path, search)?;
        if let Some(included) = self.included_children(&root, path, search) {
            let mut children = included;
            children.append(&mut root.children);
            root.children = children;
        }
        if steps < MOST_EXTENDS_STEPS
            && let Some(parent) = self.extended(&root, path, search, steps)
        {
            root = resolve_against(&parent, &root);
        }
        Some(root)
    }

    fn read_raw(&self, path: &str, search: Search) -> Option<Element> {
        let text = match search {
            Search::Latest => read_latest(self.sources, path),
            Search::Folder(source, folder) => self
                .sources
                .get(source)
                .and_then(|s| {
                    s.folders
                        .get(folder)
                        .and_then(|f| f.read(path))
                        .or_else(|| s.read(path))
                })
                .or_else(|| read_latest(self.sources, path)),
        }?;
        parse_xml(&text).ok()
    }

    /// X1: the child elements of the included file's root, when its root has the same tag.
    fn included_children(
        &self,
        root: &Element,
        path: &str,
        search: Search,
    ) -> Option<Vec<Element>> {
        let target = joined_path(path, root.attribute(INCLUDE_ATTRIBUTE)?);
        let included = self.read_raw(&target, search)?;
        (included.tag == root.tag).then_some(included.children)
    }

    /// X2, X8: the extended file, named by a guid of the table or by a path relative to this file.
    fn extended(
        &self,
        root: &Element,
        path: &str,
        search: Search,
        steps: usize,
    ) -> Option<Element> {
        let value = root.attribute(EXTENDS_ATTRIBUTE)?;
        let target = match self.guids.path_of_guid(value) {
            Some(table_path) => table_path.to_owned(),
            None => joined_path(path, value),
        };
        self.resolve(&target, search, steps + 1)
    }
}

/// A path written in a file, relative to the folder of that file, with `.` and `..` folded.
fn joined_path(from: &str, target: &str) -> String {
    let folder = from.rsplit_once('/').map_or("", |(folder, _)| folder);
    let mut parts: Vec<&str> = folder.split('/').filter(|part| !part.is_empty()).collect();
    let target = target.trim();
    for part in target.split(['/', '\\']) {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            part => parts.push(part),
        }
    }
    parts.join("/")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::appearance::files::MemoryFolder;

    fn binder_with(files: &[(&str, &str)]) -> (Vec<AppearanceSource>, GuidTable) {
        let mut folder = MemoryFolder::new();
        for (path, text) in files {
            folder = folder.with(path, text);
        }
        (
            vec![AppearanceSource::base_game(folder)],
            GuidTable::default(),
        )
    }

    #[test]
    fn paths_are_relative_to_the_file_that_names_them() {
        assert_eq!(
            joined_path("media/clothing/clothing.xml", "Inc.xml"),
            "media/clothing/Inc.xml"
        );
        assert_eq!(
            joined_path("media/clothing/items/a.xml", "../b/c.xml"),
            "media/clothing/b/c.xml"
        );
        assert_eq!(joined_path("a.xml", ".\\b.xml"), "b.xml");
        assert_eq!(joined_path("a/b.xml", "../../../x.xml"), "x.xml");
    }

    #[test]
    fn an_extending_item_replaces_matching_elements_and_keeps_the_rest() {
        let (sources, guids) = binder_with(&[
            (
                "d/Full.xml",
                "<clothingItem><m_MaleModel>m</m_MaleModel><m_FemaleModel>f</m_FemaleModel><m_BaseTextures>one</m_BaseTextures><m_BaseTextures>two</m_BaseTextures></clothingItem>",
            ),
            (
                "d/Child.xml",
                "<clothingItem x_extends='Full.xml'><m_FemaleModel>child_f</m_FemaleModel><m_BaseTextures>child_base</m_BaseTextures></clothingItem>",
            ),
        ]);
        let binder = XmlBinder {
            sources: &sources,
            guids: &guids,
        };
        let item = binder.read("d/Child.xml", Search::Latest).unwrap();
        let texts: Vec<(&str, &str)> = item
            .children
            .iter()
            .map(|c| (c.tag.as_str(), c.text.as_str()))
            .collect();
        assert_eq!(
            texts,
            [
                ("m_MaleModel", "m"),
                ("m_FemaleModel", "child_f"),
                ("m_BaseTextures", "child_base"),
                ("m_BaseTextures", "two")
            ]
        );
    }

    #[test]
    fn an_item_can_extend_a_file_named_by_a_guid() {
        let (sources, mut guids) = binder_with(&[
            (
                "d/Full.xml",
                "<clothingItem><m_MaleModel>m</m_MaleModel></clothingItem>",
            ),
            (
                "e/Child.xml",
                "<clothingItem x_extends='game-G1'><m_FemaleModel>f</m_FemaleModel></clothingItem>",
            ),
        ]);
        guids.add("game-G1", "d/Full.xml");
        let binder = XmlBinder {
            sources: &sources,
            guids: &guids,
        };
        let item = binder.read("e/Child.xml", Search::Latest).unwrap();
        assert_eq!(item.children.len(), 2);
    }

    #[test]
    fn an_include_with_the_same_root_tag_puts_the_other_files_children_first() {
        let (sources, guids) = binder_with(&[
            (
                "c/Inc.xml",
                "<outfitManager><m_MaleOutfits>a</m_MaleOutfits></outfitManager>",
            ),
            (
                "c/Main.xml",
                "<outfitManager x_include='Inc.xml'><m_MaleOutfits>b</m_MaleOutfits></outfitManager>",
            ),
            (
                "c/Other.xml",
                "<other><m_MaleOutfits>z</m_MaleOutfits></other>",
            ),
            (
                "c/Mismatch.xml",
                "<outfitManager x_include='Other.xml'><m_MaleOutfits>y</m_MaleOutfits></outfitManager>",
            ),
        ]);
        let binder = XmlBinder {
            sources: &sources,
            guids: &guids,
        };
        let main = binder.read("c/Main.xml", Search::Folder(0, 0)).unwrap();
        assert_eq!(
            main.children
                .iter()
                .map(|c| c.text.as_str())
                .collect::<Vec<_>>(),
            ["a", "b"]
        );
        let mismatch = binder.read("c/Mismatch.xml", Search::Latest).unwrap();
        assert_eq!(mismatch.children.len(), 1);
    }

    #[test]
    fn missing_malformed_looping_and_unfindable_files_never_panic() {
        let (sources, guids) = binder_with(&[
            ("a.xml", "<x x_extends='b.xml'/>"),
            ("b.xml", "<x x_extends='a.xml'/>"),
            ("bad.xml", "<x><y></x>"),
            ("lost.xml", "<x x_extends='nowhere.xml'><k>v</k></x>"),
        ]);
        let binder = XmlBinder {
            sources: &sources,
            guids: &guids,
        };
        assert!(binder.read("a.xml", Search::Latest).is_some());
        assert!(binder.read("bad.xml", Search::Latest).is_none());
        assert!(binder.read("none.xml", Search::Latest).is_none());
        assert_eq!(
            binder
                .read("lost.xml", Search::Latest)
                .unwrap()
                .children
                .len(),
            1
        );
    }
}
