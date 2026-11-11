//! The resize pass of an element (spec/ui/element-tree.md T8, T9): anchored children follow a resized parent, the table hears `onResize`, and
//! the pass goes on to the children.

use std::cell::RefCell;

use crate::logic::tree::UiTree;
use crate::types::element_callbacks::ElementCallbacks;
use crate::types::element_id::ElementId;

/// Runs the pass for `id`: (a) when the parent is marked "size changed", the element moves or stretches by the parent's change as its anchors
/// say; (b) the table's `onResize(width, height)`; (c) the same pass for each child, last child first; (d) the element is no longer marked.
///
/// The tree is not borrowed while a callback runs, so the callback may change the tree.
pub fn run_resize_pass(
	tree: &RefCell<UiTree>,
	id: ElementId,
	callbacks: &dyn ElementCallbacks,
) {
	follow_parent_size_change(&mut tree.borrow_mut(), id);
	let size = tree.borrow().get(id).map(|element| (element.width, element.height));
	if let Some((width, height)) = size {
		callbacks.on_resize(id, width, height);
	}
	let children = tree.borrow().children_of(id);
	for child in children.into_iter().rev() {
		run_resize_pass(tree, child, callbacks);
	}
	tree.borrow_mut().forget_size_change(id);
}

/// Step (a): the change of the parent's size since it was last settled, applied by the element's anchors (T8). Stretching goes through
/// `set_width` and `set_height`, so the element is itself marked "size changed" (T9).
fn follow_parent_size_change(
	tree: &mut UiTree,
	id: ElementId,
) {
	let Some(element) = tree.get(id) else {
		return;
	};
	let anchors = element.anchors;
	let Some(parent) = element.parent.and_then(|p| tree.get(p)) else {
		return;
	};
	if !parent.size_changed {
		return;
	}
	let (before_width, before_height) = parent.remembered_size;
	let (dx, dy) = (parent.width - before_width, parent.height - before_height);
	let (x, y, width, height) = (element.x, element.y, element.width, element.height);
	if anchors.bottom && !anchors.top {
		tree.get_mut(id).expect("the element was just read").y = y + dy;
	} else if anchors.bottom && anchors.top {
		tree.set_height(id, height + dy);
	}
	if anchors.right && !anchors.left {
		tree.get_mut(id).expect("the element was just read").x = x + dx;
	} else if anchors.right && anchors.left {
		tree.set_width(id, width + dx);
	}
}

#[cfg(test)]
mod tests {
	use std::cell::RefCell as Cell;

	use super::*;

	#[derive(Default)]
	struct Recorder {
		resized: Cell<Vec<(ElementId, f32, f32)>>,
	}

	impl ElementCallbacks for Recorder {
		fn update(
			&self,
			_: ElementId,
		) {
		}
		fn on_resize(
			&self,
			id: ElementId,
			width: f32,
			height: f32,
		) {
			self.resized.borrow_mut().push((id, width, height));
		}
		fn prerender(
			&self,
			_: ElementId,
		) {
		}
		fn render(
			&self,
			_: ElementId,
		) {
		}
	}

	fn parent_with_children() -> (RefCell<UiTree>, ElementId, [ElementId; 3]) {
		let mut tree = UiTree::new();
		let parent = tree.create("UIElement", None);
		let stuck = tree.create("UIElement", None);
		let bottom_right = tree.create("UIElement", None);
		let stretch = tree.create("UIElement", None);
		for child in [stuck, bottom_right, stretch] {
			tree.add_child(parent, child);
		}
		let anchors = |tree: &mut UiTree, id, left, right, top, bottom| {
			let a = &mut tree.get_mut(id).unwrap().anchors;
			(a.left, a.right, a.top, a.bottom) = (left, right, top, bottom);
		};
		anchors(&mut tree, bottom_right, false, true, false, true);
		anchors(&mut tree, stretch, true, true, true, true);
		for id in [parent, stuck, bottom_right, stretch] {
			let element = tree.get_mut(id).unwrap();
			(element.width, element.height) = (100.0, 60.0);
			tree.forget_size_change(id);
		}
		(RefCell::new(tree), parent, [stuck, bottom_right, stretch])
	}

	#[test]
	fn anchored_children_follow_the_change_of_the_parent_size() {
		let (tree, parent, [stuck, bottom_right, stretch]) = parent_with_children();
		tree.borrow_mut().set_width(parent, 140.0);
		let recorder = Recorder::default();
		run_resize_pass(&tree, parent, &recorder);
		let tree = tree.borrow();
		let place = |id| {
			let e = tree.get(id).unwrap();
			(e.x, e.y, e.width, e.height)
		};
		assert_eq!(place(stuck), (0.0, 0.0, 100.0, 60.0));
		assert_eq!(place(bottom_right), (40.0, 0.0, 100.0, 60.0));
		assert_eq!(place(stretch), (0.0, 0.0, 140.0, 60.0));
		assert!(!tree.is_size_changed(parent) && !tree.is_size_changed(stretch));
	}

	#[test]
	fn two_width_changes_before_the_pass_only_report_the_second_ones_difference() {
		let (tree, parent, [_, bottom_right, stretch]) = parent_with_children();
		tree.borrow_mut().set_width(parent, 140.0);
		tree.borrow_mut().set_width(parent, 190.0);
		run_resize_pass(&tree, parent, &Recorder::default());
		let tree = tree.borrow();
		assert_eq!(tree.get(bottom_right).unwrap().x, 50.0);
		assert_eq!(tree.get(stretch).unwrap().width, 150.0);
	}

	#[test]
	fn a_width_change_and_a_height_change_are_both_reported() {
		let (tree, parent, [_, bottom_right, stretch]) = parent_with_children();
		tree.borrow_mut().set_width(parent, 140.0);
		tree.borrow_mut().set_height(parent, 90.0);
		run_resize_pass(&tree, parent, &Recorder::default());
		let tree = tree.borrow();
		assert_eq!(
			(tree.get(bottom_right).unwrap().x, tree.get(bottom_right).unwrap().y),
			(40.0, 30.0)
		);
		assert_eq!(
			(tree.get(stretch).unwrap().width, tree.get(stretch).unwrap().height),
			(140.0, 90.0)
		);
	}

	#[test]
	fn onresize_is_heard_by_the_element_then_by_its_children_last_first() {
		let (tree, parent, [stuck, bottom_right, stretch]) = parent_with_children();
		tree.borrow_mut().set_width(parent, 140.0);
		let recorder = Recorder::default();
		run_resize_pass(&tree, parent, &recorder);
		let heard: Vec<ElementId> = recorder.resized.borrow().iter().map(|r| r.0).collect();
		assert_eq!(heard, [parent, stretch, bottom_right, stuck]);
	}
}
