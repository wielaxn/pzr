//! What every routine of the input routing needs: the tree, the calls into the Lua tables, the time and the pointer.

use std::cell::RefCell;

use super::callbacks::InputCallbacks;
use crate::logic::tree::UiTree;
use crate::types::element_id::ElementId;

/// The state one frame's input routing runs over.
pub struct Routing<'a> {
	pub tree: &'a RefCell<UiTree>,
	pub callbacks: &'a dyn InputCallbacks,
	/// The clock time of the frame in milliseconds.
	pub now_ms: f64,
	/// The pointer in window pixels.
	pub pointer: (f32, f32),
	/// Whether the tutorial holds the player's control: elements that do not ignore its loss take no input (spec/ui/input.md I4).
	pub control_lost: bool,
	/// The engine's single modal dialog slot (I20), when one is set.
	pub modal: Option<ElementId>,
}

impl Routing<'_> {
	/// The element's own scroll offsets.
	pub(super) fn scroll_of(
		&self,
		id: ElementId,
	) -> (f64, f64) {
		self.tree.borrow().get(id).map_or((0.0, 0.0), |e| (e.x_scroll, e.y_scroll))
	}

	/// The children, back-most first.
	pub(super) fn children_of(
		&self,
		id: ElementId,
	) -> Vec<ElementId> {
		self.tree.borrow().children_of(id)
	}

	/// The child's position inside `parent` as scrolled (spec/ui/element-tree.md T5, T31).
	pub(super) fn scrolled_place(
		&self,
		parent: ElementId,
		child: ElementId,
	) -> (f64, f64) {
		let tree = self.tree.borrow();
		(tree.x_scrolled(child, parent), tree.y_scrolled(child, parent))
	}

	/// The child's size.
	pub(super) fn size_of(
		&self,
		id: ElementId,
	) -> (f64, f64) {
		self.tree.borrow().get(id).map_or((0.0, 0.0), |e| (f64::from(e.width), f64::from(e.height)))
	}

	pub(super) fn is_visible(
		&self,
		id: ElementId,
	) -> bool {
		self.tree.borrow().get(id).is_some_and(|e| e.visible)
	}

	pub(super) fn is_capturing(
		&self,
		id: ElementId,
	) -> bool {
		self.tree.borrow().get(id).is_some_and(|e| e.capture_mouse)
	}

	pub(super) fn consumes_mouse_events(
		&self,
		id: ElementId,
	) -> bool {
		self.tree.borrow().get(id).is_some_and(|e| e.consume_mouse_events)
	}

	/// The tutorial's loss of control takes the input of this element (I4).
	pub(super) fn blocked_by_lost_control(
		&self,
		id: ElementId,
	) -> bool {
		self.control_lost
			&& !self.tree.borrow().get(id).is_some_and(|element| element.ignore_loss_of_control)
	}

	/// The mouse-down, mouse-up and right-button routines refuse when a draw-height cap is at or below the click's y in the element's own
	/// coordinates: the parent's cap, or the element's own (spec/ui/element-tree.md T12b).
	pub(super) fn refused_by_cap(
		&self,
		id: ElementId,
		local_y: f32,
	) -> bool {
		let tree = self.tree.borrow();
		let Some(element) = tree.get(id) else {
			return true;
		};
		let parent_cap = element.parent.and_then(|p| tree.get(p)).map(|p| p.max_draw_height);
		let caps = [parent_cap.unwrap_or(-1), element.max_draw_height];
		caps.iter().any(|&cap| cap >= 0 && f64::from(cap) <= f64::from(local_y))
	}
}
