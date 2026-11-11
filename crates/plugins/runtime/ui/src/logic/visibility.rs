//! Whether an element can be seen at all (spec/ui/element-tree.md T11).

use crate::logic::tree::UiTree;
use crate::types::element_id::ElementId;

impl UiTree {
	/// `isReallyVisible`: the element's own flag is on and, for a child, its parent's child list holds it and the parent is really visible, or,
	/// for a root element, the root list holds it. An element waiting in the pending additions is not yet really visible.
	pub fn is_really_visible(
		&self,
		id: ElementId,
	) -> bool {
		let Some(element) = self.get(id) else {
			return false;
		};
		if !element.visible {
			return false;
		}
		match element.parent {
			Some(parent) => {
				let listed = self.get(parent).is_some_and(|p| p.children.contains(&id));
				listed && self.is_really_visible(parent)
			}
			None => self.is_root(id),
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_child_is_really_visible_only_when_its_parent_is_listed_and_visible() {
		let mut tree = UiTree::new();
		let (parent, child) = (tree.create("UIElement", None), tree.create("UIElement", None));
		tree.add_child(parent, child);
		assert!(!tree.is_really_visible(child));
		tree.set_roots(vec![parent]);
		assert!(tree.is_really_visible(child));
		tree.get_mut(parent).unwrap().visible = false;
		assert!(tree.get(child).unwrap().visible);
		assert!(!tree.is_really_visible(child));
	}

	#[test]
	fn an_element_waiting_to_be_added_is_not_really_visible() {
		let mut tree = UiTree::new();
		let id = tree.create("UIElement", None);
		tree.request_root_addition(id);
		assert!(!tree.is_really_visible(id));
		tree.apply_root_changes();
		assert!(tree.is_really_visible(id));
	}
}
