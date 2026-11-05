//! Animation sets and action groups: the XML files of `media/AnimSets` and `media/actiongroups`, read with their
//! inheritance resolved (spec `spec/data/anim-sets.md` A1, A2, X1 to X6).
//!
//! The spec rests on the decompiled source with no oracle confirmation (its own status note); this reader keeps
//! to the stated rules and records the open points in `spec/QUESTIONS.md`. Nothing here evaluates states or
//! conditions (phase 5).

use std::collections::HashMap;
use std::fmt;
use std::path::{Component, Path, PathBuf};

mod inherit;
#[cfg(test)]
mod tests;

use crate::xml::{Element, XmlError, parse_xml};
pub use inherit::resolve_against;

/// The attributes that name another file (X1, X2).
const INCLUDE_ATTRIBUTE: &str = "x_include";
const EXTENDS_ATTRIBUTE: &str = "x_extends";
const XML_EXTENSION: &str = "xml";
/// Longest chain of includes and extends followed, so a ring of files cannot run for ever.
const MOST_INHERIT_STEPS: usize = 64;

/// One folder tree of XML files (an animation set root or the action group root), by relative path with `/`.
#[derive(Debug, Clone, Default)]
pub struct XmlTree {
	pub files: HashMap<String, Element>,
	/// Files that are not well-formed XML (A1: `base.xml` is empty), with the reason.
	pub unreadable: Vec<(String, String)>,
	/// X1: file ids and the tree-relative path each names.
	file_ids: HashMap<String, String>,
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

	/// Lets `x_include` and `x_extends` name a file by id as well as by path (X1): the ids of the install's file id
	/// table with the tree-relative path each names.
	pub fn set_file_ids(&mut self, ids: HashMap<String, String>) {
		self.file_ids = ids;
	}

	/// The root of a file with `x_include` and `x_extends` resolved (X2); `None` when that fails (see
	/// [`XmlTree::resolve`]).
	pub fn resolved(&self, relative: &str) -> Option<Element> {
		self.resolve(relative).ok()
	}

	/// X2: parses the file, applies the root's `x_include`, then its `x_extends`. A file that is missing, not
	/// well-formed, or that leads back to itself fails the file that names it, and so every file above it.
	pub fn resolve(&self, relative: &str) -> Result<Element, InheritError> {
		self.resolve_file(relative, &mut Vec::new())
	}

	fn resolve_file(
		&self,
		relative: &str,
		active: &mut Vec<String>,
	) -> Result<Element, InheritError> {
		if active.iter().any(|path| path == relative) || active.len() >= MOST_INHERIT_STEPS {
			return Err(InheritError::Cycle(relative.to_owned()));
		}
		let mut root = self.file(relative)?.clone();
		active.push(relative.to_owned());
		if let Some(target) = self.named_file(&root, INCLUDE_ATTRIBUTE, relative) {
			let included = self.resolve_file(&target, active)?;
			root = with_included_children(root, included);
		}
		if let Some(target) = self.named_file(&root, EXTENDS_ATTRIBUTE, relative) {
			let parent = self.resolve_file(&target, active)?;
			root = resolve_against(&parent, &root);
		}
		active.pop();
		Ok(root)
	}

	fn file(&self, relative: &str) -> Result<&Element, InheritError> {
		if let Some(root) = self.files.get(relative) {
			return Ok(root);
		}
		if self.unreadable.iter().any(|(path, _)| path == relative) {
			return Err(InheritError::Unreadable(relative.to_owned()));
		}
		Err(InheritError::Missing(relative.to_owned()))
	}

	/// X1: the tree path an attribute of the root names: a file id the table holds, else a path relative to the file
	/// that names it. A blank value names nothing.
	fn named_file(&self, root: &Element, attribute: &str, from: &str) -> Option<String> {
		let value = root.attribute(attribute)?.trim();
		if value.is_empty() {
			return None;
		}
		Some(match self.file_ids.get(value) {
			Some(path) => path.clone(),
			None => joined_path(from, value),
		})
	}
}

/// Why a file could not be resolved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InheritError {
	/// The file, or a file it names, is not in the tree.
	Missing(String),
	/// The file, or a file it names, is not well-formed XML.
	Unreadable(String),
	/// The files name each other in a ring (or a chain longer than any real one).
	Cycle(String),
}

impl fmt::Display for InheritError {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			InheritError::Missing(path) => write!(f, "{path} is not there"),
			InheritError::Unreadable(path) => write!(f, "{path} is not well-formed"),
			InheritError::Cycle(path) => write!(f, "{path} includes or extends itself"),
		}
	}
}

impl std::error::Error for InheritError {}

/// X2a: the included root's children go before the including root's own when both roots have the same tag.
fn with_included_children(mut root: Element, included: Element) -> Element {
	if included.tag != root.tag {
		return root;
	}
	let mut children = included.children;
	children.append(&mut root.children);
	root.children = children;
	root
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
