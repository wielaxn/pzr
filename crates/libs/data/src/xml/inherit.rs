//! X3 to X5 of spec `spec/data/anim-sets.md`: an element resolved against the element it extends.
//!
//! The result has the child's tag; its attributes are the parent's with the child's values written over them, then the
//! child's new ones; its text is dropped and its children are the parent's, each matched child resolved in the
//! parent's place and each unmatched child appended. An element whose content is only text replaces the matched parent
//! element whole.

use std::collections::HashMap;

use crate::xml::Element;

const NAME_ATTRIBUTE: &str = "x_name";
/// The key an element without a name has among the siblings of its tag: its position.
const POSITION_KEY_PREFIX: &str = "node_";

/// X3 to X5: `child` resolved against `parent`.
pub fn resolve_against(parent: &Element, child: &Element) -> Element {
	if is_text_only(child) {
		return child.clone();
	}
	Element {
		tag: child.tag.clone(),
		attributes: merged_attributes(parent, child),
		children: merged_children(parent, child),
		text: String::new(),
	}
}

/// X5: content that is only text (no child elements, not just white space).
fn is_text_only(element: &Element) -> bool {
	element.children.is_empty() && !element.text.trim().is_empty()
}

/// X3: the parent's attributes in order, with the child's values in place, then the child's new attributes.
fn merged_attributes(parent: &Element, child: &Element) -> Vec<(String, String)> {
	let mut attributes = parent.attributes.clone();
	for (name, value) in &child.attributes {
		match attributes.iter_mut().find(|(existing, _)| existing == name) {
			Some(existing) => existing.1 = value.clone(),
			None => attributes.push((name.clone(), value.clone())),
		}
	}
	attributes
}

/// One child element in a table of siblings.
struct Sibling {
	element: Element,
	/// The non-blank `x_name`, if it has one.
	name: Option<String>,
	/// The number of keys its tag already had when it was added.
	position: usize,
}

impl Sibling {
	/// X4: the name when it has one, else its position among the siblings of its tag.
	fn key(&self) -> String {
		match &self.name {
			Some(name) => name.clone(),
			None => format!("{POSITION_KEY_PREFIX}{}", self.position),
		}
	}
}

/// The children of an element in order, and for each tag the keys that find them. A second sibling with a key its tag
/// already holds takes that key over and does not add a position.
#[derive(Default)]
struct SiblingTable {
	siblings: Vec<Sibling>,
	keys_by_tag: HashMap<String, Vec<(String, usize)>>,
}

impl SiblingTable {
	fn of(element: &Element) -> SiblingTable {
		let mut table = SiblingTable::default();
		for child in &element.children {
			table.add(child.clone());
		}
		table
	}

	fn add(&mut self, element: Element) {
		let position = self.keys_by_tag.get(&element.tag).map_or(0, Vec::len);
		let name = element
			.attribute(NAME_ATTRIBUTE)
			.map(str::trim)
			.filter(|name| !name.is_empty())
			.map(str::to_owned);
		self.insert(Sibling {
			element,
			name,
			position,
		});
	}

	/// Adds a sibling under its own key, taking the key over from an earlier sibling that has it.
	fn insert(&mut self, sibling: Sibling) {
		let key = sibling.key();
		let id = self.siblings.len();
		let keys = self
			.keys_by_tag
			.entry(sibling.element.tag.clone())
			.or_default();
		match keys.iter_mut().find(|(existing, _)| *existing == key) {
			Some(slot) => slot.1 = id,
			None => keys.push((key, id)),
		}
		self.siblings.push(sibling);
	}

	/// X4: a named child finds the sibling of its tag with that key; an unnamed one the first of its tag that was
	/// added at its position, named or not.
	fn find_match(&self, candidate: &Sibling) -> Option<usize> {
		let keys = self.keys_by_tag.get(&candidate.element.tag)?;
		match &candidate.name {
			Some(name) => keys.iter().find(|(key, _)| key == name).map(|(_, id)| *id),
			None => keys
				.iter()
				.map(|(_, id)| *id)
				.find(|id| self.siblings[*id].position == candidate.position),
		}
	}
}

/// X4: matched children are resolved in the parent's place, in the order the children come; unmatched ones are
/// appended after all the parent's, and can be found by the children after them.
fn merged_children(parent: &Element, child: &Element) -> Vec<Element> {
	let mut table = SiblingTable::of(parent);
	for candidate in SiblingTable::of(child).siblings {
		match table.find_match(&candidate) {
			Some(id) => {
				let found = &mut table.siblings[id].element;
				*found = resolve_against(found, &candidate.element);
			}
			None => table.insert(candidate),
		}
	}
	table.siblings.into_iter().map(|s| s.element).collect()
}
