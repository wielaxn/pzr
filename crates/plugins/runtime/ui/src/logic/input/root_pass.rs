//! The pass over the root list for one mouse button (spec/ui/input.md I3, I4, I10).

use super::button_routines::{
	Outside, Phase, Side, left_down, left_up, outside, right_down, right_up,
};
use super::callbacks::names;
use super::routing::Routing;
use crate::types::element_id::ElementId;

/// What a root element answers to "is the pointer on you" (I4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverTest {
	/// The element takes no input now: the tutorial holds control, it is invisible, or another element is the modal dialog.
	Ignore,
	/// The pointer is off the element.
	Outside,
	/// The element is capturing or the pointer is on it.
	Over,
}

/// The over test of a root element (I4): capture is checked after visibility and modality and before the rectangle.
pub fn over_test(
	routing: &Routing<'_>,
	id: ElementId,
) -> OverTest {
	let modal_elsewhere =
		routing.modal.is_some_and(|modal| modal != id && routing.is_visible(modal));
	if routing.blocked_by_lost_control(id) || !routing.is_visible(id) || modal_elsewhere {
		return OverTest::Ignore;
	}
	if routing.is_capturing(id) {
		return OverTest::Over;
	}
	let (x, y) = routing.pointer;
	if routing.tree.borrow().is_over_element(id, x, y) {
		OverTest::Over
	} else {
		OverTest::Outside
	}
}

/// The position of the pointer relative to a root element: not cut to whole pixels.
fn relative_to(
	routing: &Routing<'_>,
	id: ElementId,
) -> (f32, f32) {
	let tree = routing.tree.borrow();
	tree.get(id).map_or(routing.pointer, |e| (routing.pointer.0 - e.x, routing.pointer.1 - e.y))
}

/// Offers the press of a button to the root elements front to back. An element the pointer is on gets the press and a consumed press ends the
/// walk; an element it is off gets the outside call. Returns whether a root consumed it. Buttons after the right one have no routine that
/// consumes: each element the pointer is on is told (I10).
pub fn route_press(
	routing: &Routing<'_>,
	button: usize,
) -> bool {
	let roots = routing.tree.borrow().roots().to_vec();
	for &root in roots.iter().rev() {
		let point = relative_to(routing, root);
		match over_test(routing, root) {
			OverTest::Ignore => {}
			OverTest::Outside => outside_press(routing, root, point, button),
			OverTest::Over => {
				if press(routing, root, point, button) {
					return true;
				}
			}
		}
	}
	false
}

fn press(
	routing: &Routing<'_>,
	root: ElementId,
	point: (f32, f32),
	button: usize,
) -> bool {
	match button {
		0 => left_down(routing, root, point),
		1 => right_down(routing, root, point),
		_ => extra_button_down(routing, root, button),
	}
}

fn outside_press(
	routing: &Routing<'_>,
	root: ElementId,
	point: (f32, f32),
	button: usize,
) {
	if let Some(side) = side_of(button) {
		outside(routing, root, point, Outside::of(side, Phase::Down));
	}
}

fn side_of(button: usize) -> Option<Side> {
	match button {
		0 => Some(Side::Left),
		1 => Some(Side::Right),
		_ => None,
	}
}

/// Offers the release of a button to the root elements the same way. Buttons after the right one have no release routine.
pub fn route_release(
	routing: &Routing<'_>,
	button: usize,
) -> bool {
	let Some(side) = side_of(button) else {
		return false;
	};
	let roots = routing.tree.borrow().roots().to_vec();
	for &root in roots.iter().rev() {
		let point = relative_to(routing, root);
		match over_test(routing, root) {
			OverTest::Ignore => {}
			OverTest::Outside => outside(routing, root, point, Outside::of(side, Phase::Up)),
			OverTest::Over => {
				let consumed = match side {
					Side::Left => left_up(routing, root, point),
					Side::Right => right_up(routing, root, point),
				};
				if consumed {
					return true;
				}
			}
		}
	}
	false
}

/// The press of an extra button on a root element: its table is told only when it asked for extra mouse events and no child is under the
/// pointer; it never consumes (I10).
fn extra_button_down(
	routing: &Routing<'_>,
	root: ElementId,
	button: usize,
) -> bool {
	let wants =
		routing.tree.borrow().get(root).is_some_and(|e| e.visible && e.want_extra_mouse_events);
	if wants
		&& routing.callbacks.has(root, names::MOUSE_BUTTON_DOWN)
		&& !child_is_under_pointer(routing, root)
	{
		routing.callbacks.call(root, names::MOUSE_BUTTON_DOWN, &[button as f64]);
	}
	false
}

fn child_is_under_pointer(
	routing: &Routing<'_>,
	root: ElementId,
) -> bool {
	let (x, y) = routing.pointer;
	let tree = routing.tree.borrow();
	tree.children_of(root).into_iter().any(|child| tree.is_point_over(child, x, y))
}
