//! Animation sets and action groups: the XML files of `media/AnimSets` and `media/actiongroups`, read with their
//! inheritance resolved (spec `spec/data/anim-sets.md` A1, A2, X1 to X6).
//!
//! The spec rests on the decompiled source with no oracle confirmation (its own status note); this reader keeps
//! to the stated rules and records the open points in `spec/QUESTIONS.md`. Nothing here evaluates states or
//! conditions (phase 5).

use std::collections::HashMap;
use std::path::{Component, Path, PathBuf};

use crate::xml::{Element, XmlError, parse_xml};

/// The attributes that name another file (X1, X2) and an element's key (X4).
const INCLUDE_ATTRIBUTE: &str = "x_include";
const EXTENDS_ATTRIBUTE: &str = "x_extends";
const NAME_ATTRIBUTE: &str = "x_name";
const XML_EXTENSION: &str = "xml";
/// Longest `x_extends` chain followed, so a loop cannot run for ever.
const MOST_EXTENDS_STEPS: usize = 64;

/// One folder tree of XML files (an animation set root or the action group root), by relative path with `/`.
#[derive(Debug, Clone, Default)]
pub struct XmlTree {
    pub files: HashMap<String, Element>,
    /// Files that are not well-formed XML (A1: `base.xml` is empty), with the reason.
    pub unreadable: Vec<(String, String)>,
}

impl XmlTree {
    /// Reads every `.xml` file below a folder, at any depth.
    pub fn read_folder(root: &Path) -> std::io::Result<XmlTree> {
        let mut tree = XmlTree::default();
        let mut folders = vec![root.to_path_buf()];
        while let Some(folder) = folders.pop() {
            for entry in std::fs::read_dir(&folder)? {
                let path = entry?.path();
                if path.is_dir() {
                    folders.push(path);
                } else if path
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case(XML_EXTENSION))
                {
                    let relative = relative_text(root, &path);
                    let text = String::from_utf8_lossy(&std::fs::read(&path)?).into_owned();
                    tree.add(&relative, &text);
                }
            }
        }
        Ok(tree)
    }

    /// Adds one file's text under its relative path.
    pub fn add(&mut self, relative: &str, text: &str) {
        match parse_xml(text) {
            Ok(root) => {
                self.files.insert(relative.to_owned(), root);
            }
            Err(XmlError { reason, .. }) => self.unreadable.push((relative.to_owned(), reason)),
        }
    }

    /// The root of a file with `x_extends` (X2) and `x_include` (X1) resolved; `None` for an unknown path.
    pub fn resolved(&self, relative: &str) -> Option<Element> {
        self.resolve_steps(relative, 0)
    }

    fn resolve_steps(&self, relative: &str, steps: usize) -> Option<Element> {
        let mut root = self.files.get(relative)?.clone();
        if let Some(target) = root
            .attribute(INCLUDE_ATTRIBUTE)
            .map(|t| joined_path(relative, t))
            && let Some(included) = self.files.get(&target).filter(|inc| inc.tag == root.tag)
        {
            let mut children = included.children.clone();
            children.append(&mut root.children);
            root.children = children;
        }
        if let Some(target) = root
            .attribute(EXTENDS_ATTRIBUTE)
            .map(|t| joined_path(relative, t))
            && steps < MOST_EXTENDS_STEPS
            && let Some(parent) = self.resolve_steps(&target, steps + 1)
        {
            root = resolve_against(&parent, &root);
        }
        Some(root)
    }
}

fn relative_text(root: &Path, path: &Path) -> String {
    let relative = path.strip_prefix(root).unwrap_or(path);
    relative
        .components()
        .map(|c| c.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

/// X1, X2: a path relative to the file that names it, with `.` and `..` folded.
fn joined_path(from: &str, target: &str) -> String {
    let base = Path::new(from).parent().unwrap_or(Path::new(""));
    let mut parts: Vec<String> = Vec::new();
    for component in base.join(target.replace('\\', "/")).components() {
        match component {
            Component::ParentDir => {
                parts.pop();
            }
            Component::Normal(part) => parts.push(part.to_string_lossy().into_owned()),
            _ => {}
        }
    }
    PathBuf::from(parts.join("/"))
        .to_string_lossy()
        .into_owned()
}

/// X3 to X5: an element resolved against its parent element.
pub fn resolve_against(parent: &Element, child: &Element) -> Element {
    if is_text_only(child) {
        return child.clone();
    }
    let mut attributes = parent.attributes.clone();
    for (key, value) in &child.attributes {
        match attributes.iter_mut().find(|(k, _)| k == key) {
            Some(existing) => existing.1 = value.clone(),
            None => attributes.push((key.clone(), value.clone())),
        }
    }
    Element {
        tag: child.tag.clone(),
        attributes,
        children: merged_children(parent, child),
        text: if child.text.trim().is_empty() {
            parent.text.clone()
        } else {
            child.text.clone()
        },
    }
}

/// X5: content that is only text (no child elements, not just white space).
fn is_text_only(element: &Element) -> bool {
    element.children.is_empty() && !element.text.trim().is_empty()
}

/// X4: the key of a child: its non-blank `x_name`, else its position among the siblings of its tag.
fn child_keys(children: &[Element]) -> Vec<(String, String)> {
    let mut counts: HashMap<&str, usize> = HashMap::new();
    children
        .iter()
        .map(|c| {
            let position = counts.entry(c.tag.as_str()).or_default();
            let key = match c.attribute(NAME_ATTRIBUTE).filter(|n| !n.trim().is_empty()) {
                Some(name) => format!("name:{name}"),
                None => format!("index:{position}"),
            };
            *position += 1;
            (c.tag.clone(), key)
        })
        .collect()
}

/// X4: parent children stay in place, matched ones resolved; unmatched child elements are appended.
fn merged_children(parent: &Element, child: &Element) -> Vec<Element> {
    let parent_keys = child_keys(&parent.children);
    let child_keys = child_keys(&child.children);
    let mut merged: Vec<Element> = parent.children.clone();
    for (element, key) in child.children.iter().zip(&child_keys) {
        match parent_keys.iter().position(|k| k == key) {
            Some(i) => merged[i] = resolve_against(&parent.children[i], element),
            None => merged.push(element.clone()),
        }
    }
    merged
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree(files: &[(&str, &str)]) -> XmlTree {
        let mut tree = XmlTree::default();
        files.iter().for_each(|(path, text)| tree.add(path, text));
        tree
    }

    #[test]
    fn an_extending_node_overrides_attributes_and_children_by_name_and_position() {
        let t = tree(&[
            (
                "set/base.xml",
                "<animNode a='1' b='2'><m_Name>Base</m_Name><m_Transitions><m_Target>A</m_Target></m_Transitions><m_Transitions><m_Target>B</m_Target></m_Transitions><e x_name='k'><v>1</v></e></animNode>",
            ),
            (
                "set/state/child.xml",
                "<animNode x_extends='../base.xml' b='3' c='4'><m_Name>Child</m_Name><m_Transitions /><m_Transitions><m_Target>C</m_Target></m_Transitions><e x_name='k'><w>2</w></e><extra/></animNode>",
            ),
        ]);
        let node = t.resolved("set/state/child.xml").unwrap();
        let attributes: Vec<(&str, &str)> = node
            .attributes
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();
        assert_eq!(
            attributes,
            [
                ("a", "1"),
                ("b", "3"),
                ("x_extends", "../base.xml"),
                ("c", "4")
            ]
        );
        assert_eq!(node.child("m_Name").unwrap().text, "Child");
        let targets: Vec<&str> = node
            .children
            .iter()
            .filter(|c| c.tag == "m_Transitions")
            .map(|c| c.child("m_Target").unwrap().text.as_str())
            .collect();
        assert_eq!(targets, ["A", "C"]);
        let e = node.child("e").unwrap();
        assert_eq!(
            e.children
                .iter()
                .map(|c| c.tag.as_str())
                .collect::<Vec<_>>(),
            ["v", "w"]
        );
        assert_eq!(node.children.last().unwrap().tag, "extra");
    }

    #[test]
    fn an_include_puts_the_included_children_first_when_the_root_tag_matches() {
        let t = tree(&[
            (
                "g/common.xml",
                "<transitions><transition><transitionTo>idle</transitionTo></transition></transitions>",
            ),
            (
                "g/state/to.xml",
                "<transitions x_include='../common.xml'><transition><transitionTo>run</transitionTo></transition></transitions>",
            ),
            ("g/other.xml", "<other><x/></other>"),
            (
                "g/state/mismatch.xml",
                "<transitions x_include='../other.xml'><y/></transitions>",
            ),
        ]);
        let resolved = t.resolved("g/state/to.xml").unwrap();
        let targets: Vec<&str> = resolved
            .children
            .iter()
            .map(|c| c.child("transitionTo").unwrap().text.as_str())
            .collect();
        assert_eq!(targets, ["idle", "run"]);
        assert_eq!(
            t.resolved("g/state/mismatch.xml").unwrap().children.len(),
            1
        );
    }

    #[test]
    fn empty_files_are_unreadable_and_extends_loops_end() {
        let t = tree(&[
            ("base.xml", ""),
            ("a.xml", "<n x_extends='b.xml'/>"),
            ("b.xml", "<n x_extends='a.xml'/>"),
        ]);
        assert_eq!(t.unreadable.len(), 1);
        assert!(t.resolved("a.xml").is_some());
    }
}
