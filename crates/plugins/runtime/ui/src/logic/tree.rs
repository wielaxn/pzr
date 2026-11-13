//! The element tree: every element ever made, the root list with its deferred changes, the child lists and the absolute positions.
//! spec/ui/element-tree.md: T1 (a fresh element), T4 (float storage), T5 (absolute position), T8 (remembered size), T13 (root list
//! changes wait for the next update), T15 (child lists), T18 (bring to top is recorded).

use crate::types::element::Element;
use crate::types::element_id::ElementId;

/// All elements of one interface, and the root list.
#[derive(Debug, Default)]
pub struct UiTree {
	elements: Vec<Element>,
	roots: Vec<ElementId>,
	pending_additions: Vec<ElementId>,
	pending_removals: Vec<ElementId>,
	/// The elements asked to come to the top since the last reorder, in the order of the asks (T18).
	raise_requests: Vec<ElementId>,
}

impl UiTree {
	/// An empty tree.
	pub fn new() -> UiTree {
		UiTree::default()
	}

	/// Makes a fresh element in no list (T1).
	pub fn create(
		&mut self,
		class_name: &str,
		table_slot: Option<usize>,
	) -> ElementId {
		self.elements.push(Element::fresh(class_name, table_slot));
		ElementId((self.elements.len() - 1) as u32)
	}

	/// How many elements were ever made.
	pub fn element_count(&self) -> usize {
		self.elements.len()
	}

	/// The element, or none when the tree never made that id.
	pub fn get(
		&self,
		id: ElementId,
	) -> Option<&Element> {
		self.elements.get(id.index())
	}

	/// The element for changing, or none when the tree never made that id.
	pub fn get_mut(
		&mut self,
		id: ElementId,
	) -> Option<&mut Element> {
		self.elements.get_mut(id.index())
	}

	/// The root list, back to front, as it stands after the last applied changes.
	pub fn roots(&self) -> &[ElementId] {
		&self.roots
	}

	/// Appends `child` to the end of `parent`'s child list and sets its parent. It is not taken out of a former parent's list and duplicates
	/// are not checked (T15).
	pub fn add_child(
		&mut self,
		parent: ElementId,
		child: ElementId,
	) {
		if self.get(parent).is_none() || self.get(child).is_none() {
			return;
		}
		self.elements[parent.index()].children.push(child);
		self.elements[child.index()].parent = Some(parent);
	}

	/// Removes the first occurrence of `child` from `parent`'s list and clears the child's parent (T15).
	pub fn remove_child(
		&mut self,
		parent: ElementId,
		child: ElementId,
	) {
		let Some(element) = self.get_mut(parent) else {
			return;
		};
		if let Some(position) = element.children.iter().position(|&c| c == child) {
			element.children.remove(position);
		}
		if let Some(removed) = self.get_mut(child) {
			removed.parent = None;
		}
	}

	/// Moves `child` to the end of `parent`'s child list at once (`parent:BringToTop(child)`, T18). A child the list does not hold stays out.
	pub fn bring_child_to_end(
		&mut self,
		parent: ElementId,
		child: ElementId,
	) {
		let Some(element) = self.get_mut(parent) else {
			return;
		};
		if let Some(position) = element.children.iter().position(|&c| c == child) {
			element.children.remove(position);
			element.children.push(child);
		}
	}

	/// Empties `parent`'s child list. The removed children keep their parent link (T15).
	pub fn clear_children(
		&mut self,
		parent: ElementId,
	) {
		if let Some(element) = self.get_mut(parent) {
			element.children.clear();
		}
	}

	/// `AddUI`: the element is removed from both pending lists and put in both, so it ends up re-appended on top at the next update (T13).
	pub fn request_root_addition(
		&mut self,
		id: ElementId,
	) {
		self.pending_additions.retain(|&e| e != id);
		self.pending_removals.retain(|&e| e != id);
		self.pending_additions.push(id);
		self.pending_removals.push(id);
	}

	/// `RemoveElement`: the element leaves the pending additions and waits in the pending removals (T13).
	pub fn request_root_removal(
		&mut self,
		id: ElementId,
	) {
		self.pending_additions.retain(|&e| e != id);
		if !self.pending_removals.contains(&id) {
			self.pending_removals.push(id);
		}
	}

	/// Applies the waiting root list changes: all removals first, then all additions appended in the order asked (T13).
	pub fn apply_root_changes(&mut self) {
		let removals = std::mem::take(&mut self.pending_removals);
		self.roots.retain(|id| !removals.contains(id));
		let additions = std::mem::take(&mut self.pending_additions);
		self.roots.extend(additions);
	}

	/// Empties the root list and both pending lists at once (`clearArrays`, T13).
	pub fn clear_roots(&mut self) {
		self.roots.clear();
		self.pending_additions.clear();
		self.pending_removals.clear();
	}

	/// Records that the element asked to come to the top (T18): in the list of all asks, which the root reorder of the next update acts on, and,
	/// when the element has a parent, in the parent's own list, which the parent's next update acts on.
	pub fn request_bring_to_top(
		&mut self,
		id: ElementId,
	) {
		self.raise_requests.push(id);
		let parent = self.get(id).and_then(|element| element.parent);
		if let Some(parent) = parent.and_then(|p| self.get_mut(p)) {
			parent.raised_children.push(id);
		}
	}

	/// The elements asked to come to the top since the last reorder, in the order of the asks.
	pub fn raise_requests(&self) -> &[ElementId] {
		&self.raise_requests
	}

	/// Takes the list of asks to come to the top, leaving it empty (the root reorder does, T17).
	pub fn take_raise_requests(&mut self) -> Vec<ElementId> {
		std::mem::take(&mut self.raise_requests)
	}

	/// Moves the children that asked to come to the top to the end of `parent`'s child list, in the order they stand in the list (not the order
	/// of the asks), and empties the asks (T20 step 1).
	pub fn move_raised_children_to_end(
		&mut self,
		parent: ElementId,
	) {
		let Some(element) = self.get_mut(parent) else {
			return;
		};
		let raised = std::mem::take(&mut element.raised_children);
		if raised.is_empty() {
			return;
		}
		let (kept, moved): (Vec<ElementId>, Vec<ElementId>) =
			element.children.iter().partition(|child| !raised.contains(child));
		element.children = kept;
		element.children.extend(moved);
	}

	/// Replaces the root list at once, bypassing the pending lists (`UIManager.setUI`, and the reorder of the frame).
	pub fn set_roots(
		&mut self,
		roots: Vec<ElementId>,
	) {
		self.roots = roots;
	}

	/// The children of an element, back-most first (a copy, so a callback may change the list while the frame walks it).
	pub fn children_of(
		&self,
		id: ElementId,
	) -> Vec<ElementId> {
		self.get(id).map(|element| element.children.clone()).unwrap_or_default()
	}

	/// Whether the element is marked "size changed" (T8).
	pub fn is_size_changed(
		&self,
		id: ElementId,
	) -> bool {
		self.get(id).is_some_and(|element| element.size_changed)
	}

	/// Whether the root list holds the element.
	pub fn is_root(
		&self,
		id: ElementId,
	) -> bool {
		self.roots.contains(&id)
	}

	/// The x of the element in window pixels: its own whole x plus the parent chain, plus the parent's scroll where it scrolls its children
	/// and this element scrolls with it. Each level is cut toward zero separately (T5).
	pub fn absolute_x(
		&self,
		id: ElementId,
	) -> i32 {
		self.absolute(id, |e| e.x, |e| e.x_scroll)
	}

	/// The y of the element in window pixels (T5).
	pub fn absolute_y(
		&self,
		id: ElementId,
	) -> i32 {
		self.absolute(id, |e| e.y, |e| e.y_scroll)
	}

	fn absolute(
		&self,
		id: ElementId,
		place: impl Fn(&Element) -> f32 + Copy,
		scroll: impl Fn(&Element) -> f64 + Copy,
	) -> i32 {
		let Some(element) = self.get(id) else {
			return 0;
		};
		let own = place(element).trunc() as i32;
		let Some(parent) = element.parent.and_then(|p| self.get(p)) else {
			return own;
		};
		let scrolled = if parent.scroll_children && element.scroll_with_parent {
			scroll(parent).trunc() as i32
		} else {
			0
		};
		own + scrolled + element.parent.map_or(0, |p| self.absolute(p, place, scroll))
	}

	/// Sets the width. A changed value marks the element "size changed" and remembers the width before this call (T8).
	pub fn set_width(
		&mut self,
		id: ElementId,
		width: f32,
	) {
		let Some(element) = self.get_mut(id) else {
			return;
		};
		if element.width != width {
			element.remembered_size.0 = element.width;
			element.size_changed = true;
		}
		element.width = width;
	}

	/// Sets the height. A changed value marks the element "size changed" and remembers the height before this call (T8).
	pub fn set_height(
		&mut self,
		id: ElementId,
		height: f32,
	) {
		let Some(element) = self.get_mut(id) else {
			return;
		};
		if element.height != height {
			element.remembered_size.1 = element.height;
			element.size_changed = true;
		}
		element.height = height;
	}

	/// Sets the remembered size to the current size, so the next resize pass sees no change to follow. The element keeps its "size changed" mark, and its
	/// `onResize` still runs at the next update (`ignoreWidthChange`, the silent size setters, the anchor setters, T8).
	pub fn forget_size_change(
		&mut self,
		id: ElementId,
	) {
		if let Some(element) = self.get_mut(id) {
			element.remembered_size = (element.width, element.height);
		}
	}

	/// Ends the resize pass of an element: clears the "size changed" mark and settles the remembered size (T8 step d).
	pub fn settle_size(
		&mut self,
		id: ElementId,
	) {
		if let Some(element) = self.get_mut(id) {
			element.size_changed = false;
		}
		self.forget_size_change(id);
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_fresh_element_has_the_defaults_of_the_spec() {
		let mut tree = UiTree::new();
		let id = tree.create("UIElement", None);
		let element = tree.get(id).unwrap();
		assert_eq!((element.x, element.y, element.width, element.height), (0.0, 0.0, 256.0, 256.0));
		assert!(element.visible && element.enabled && element.consume_mouse_events);
		assert!(element.anchors.left && element.anchors.top);
		assert!(!element.anchors.right && !element.anchors.bottom);
		assert_eq!(element.max_draw_height, -1);
		assert!(tree.roots().is_empty());
	}

	#[test]
	fn the_absolute_position_cuts_each_level_and_adds_the_scroll_of_a_scrolling_parent() {
		let mut tree = UiTree::new();
		let (outer, inner, leaf) = (
			tree.create("UIElement", None),
			tree.create("UIElement", None),
			tree.create("UIElement", None),
		);
		tree.add_child(outer, inner);
		tree.add_child(inner, leaf);
		tree.get_mut(outer).unwrap().x = 10.9;
		tree.get_mut(inner).unwrap().x = 5.9;
		tree.get_mut(leaf).unwrap().x = 1.9;
		assert_eq!(tree.absolute_x(leaf), 10 + 5 + 1);
		tree.get_mut(inner).unwrap().scroll_children = true;
		tree.get_mut(inner).unwrap().x_scroll = -3.5;
		assert_eq!(tree.absolute_x(leaf), 10 + 5 - 3 + 1);
		tree.get_mut(leaf).unwrap().scroll_with_parent = false;
		assert_eq!(tree.absolute_x(leaf), 10 + 5 + 1);
	}

	#[test]
	fn root_list_changes_wait_for_the_update_and_a_second_add_re_appends_on_top() {
		let mut tree = UiTree::new();
		let (a, b) = (tree.create("UIElement", None), tree.create("UIElement", None));
		tree.request_root_addition(a);
		tree.request_root_addition(b);
		assert!(tree.roots().is_empty());
		tree.apply_root_changes();
		assert_eq!(tree.roots(), [a, b]);
		tree.request_root_addition(a);
		tree.apply_root_changes();
		assert_eq!(tree.roots(), [b, a]);
		tree.request_root_removal(b);
		assert_eq!(tree.roots(), [b, a]);
		tree.apply_root_changes();
		assert_eq!(tree.roots(), [a]);
	}

	#[test]
	fn removing_a_child_clears_its_parent_but_clearing_the_list_does_not() {
		let mut tree = UiTree::new();
		let (parent, first, second) = (
			tree.create("UIElement", None),
			tree.create("UIElement", None),
			tree.create("UIElement", None),
		);
		tree.add_child(parent, first);
		tree.add_child(parent, second);
		tree.remove_child(parent, first);
		assert_eq!(tree.get(first).unwrap().parent, None);
		tree.clear_children(parent);
		assert!(tree.get(parent).unwrap().children.is_empty());
		assert_eq!(tree.get(second).unwrap().parent, Some(parent));
	}

	#[test]
	fn a_size_change_remembers_the_width_and_the_height_before_the_latest_call_of_each() {
		let mut tree = UiTree::new();
		let id = tree.create("UIElement", None);
		tree.set_width(id, 300.0);
		tree.set_height(id, 100.0);
		tree.set_width(id, 320.0);
		let element = tree.get(id).unwrap();
		assert!(element.size_changed);
		assert_eq!(element.remembered_size, (300.0, 256.0));
		tree.forget_size_change(id);
		let element = tree.get(id).unwrap();
		assert!(element.size_changed);
		assert_eq!(element.remembered_size, (320.0, 100.0));
		tree.settle_size(id);
		assert!(!tree.get(id).unwrap().size_changed);
	}
}
