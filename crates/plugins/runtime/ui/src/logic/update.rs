//! The interface update of a frame (spec/ui/element-tree.md T19 steps 1, 4, 5 and 7; T20): the root list changes, the tick gate, the reorder
//! and the update of every root element and its subtree.

use std::cell::RefCell;

use crate::logic::resize::run_resize_pass;
use crate::logic::root_order::{ParentedRoot, reorder_roots};
use crate::logic::tree::UiTree;
use crate::types::element_callbacks::ElementCallbacks;
use crate::types::element_id::ElementId;
use crate::types::frame_clock::FrameClock;

/// The class name of the text entry box: its update is its own and runs nothing of the generic element's (spec/ui/input.md I27).
const TEXT_BOX_CLASS: &str = "UITextBox2";

/// The update of one frame at time `now_ms`: pending root list changes are applied, the tick gate is set, the root list is reordered and every
/// root element is updated in list order. A root with a parent ends the update at the reorder (T14); the error says which.
pub fn update_interface(
	tree: &RefCell<UiTree>,
	clock: &mut FrameClock,
	now_ms: f64,
	callbacks: &dyn ElementCallbacks,
) -> Result<(), ParentedRoot> {
	begin_update(tree, clock, now_ms)?;
	update_roots(tree, clock.tick, callbacks);
	Ok(())
}

/// The first half of the update: the pending root list changes are applied, the tick gate is set and the root list is reordered (T19 steps 1, 4
/// and 5). The input routing (step 6) comes after it and the root updates (step 7) after that.
pub fn begin_update(
	tree: &RefCell<UiTree>,
	clock: &mut FrameClock,
	now_ms: f64,
) -> Result<(), ParentedRoot> {
	tree.borrow_mut().apply_root_changes();
	clock.begin_frame(now_ms);
	reorder_roots(&mut tree.borrow_mut())
}

/// The second half of the update: every root element is updated in list order (T19 step 7).
pub fn update_roots(
	tree: &RefCell<UiTree>,
	tick: bool,
	callbacks: &dyn ElementCallbacks,
) {
	let roots = tree.borrow().roots().to_vec();
	for root in roots {
		update_element(tree, root, tick, callbacks);
	}
}

/// Updates one element, when it is enabled: raised children move to the end of the child list, the `update` callback runs on a tick, the
/// resize pass runs when the size changed, and the children are updated back to front (T20). A disabled element does none of this for itself
/// or its subtree.
pub fn update_element(
	tree: &RefCell<UiTree>,
	id: ElementId,
	tick: bool,
	callbacks: &dyn ElementCallbacks,
) {
	if !tree.borrow().get(id).is_some_and(|element| element.enabled) {
		return;
	}
	if tree.borrow().get(id).is_some_and(|element| element.class_name == TEXT_BOX_CLASS) {
		callbacks.update_text_box(id);
		return;
	}
	tree.borrow_mut().move_raised_children_to_end(id);
	if tick {
		callbacks.update(id);
	}
	callbacks.update_every_frame(id);
	if tree.borrow().is_size_changed(id) {
		run_resize_pass(tree, id, callbacks);
	}
	let children = tree.borrow().children_of(id);
	for child in children {
		update_element(tree, child, tick, callbacks);
	}
}
