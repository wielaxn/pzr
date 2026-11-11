//! Routing of the mouse wheel (spec/ui/input.md I16).

use super::callbacks::names;
use super::pointer_move::plain_rectangle_holds;
use super::routing::Routing;
use crate::types::element_id::ElementId;

/// The direction a wheel value is handed to the elements as: +1 for a wheel that turned down (a negative value), -1 for up.
pub fn element_direction(wheel: i32) -> f64 {
	if wheel < 0 {
		1.0
	} else {
		-1.0
	}
}

/// Offers a turn of the wheel to the root elements front to back: those the pointer is over (nothing in front covering it) and the capturing
/// ones, until one consumes it. Returns whether an element consumed it.
pub fn route_wheel(
	routing: &Routing<'_>,
	wheel: i32,
) -> bool {
	let direction = element_direction(wheel);
	let roots = routing.tree.borrow().roots().to_vec();
	for &root in roots.iter().rev() {
		let (x, y) = routing.pointer;
		let over = routing.tree.borrow().is_point_over(root, x, y);
		if (over || routing.is_capturing(root)) && element_wheel(routing, root, direction) {
			return true;
		}
	}
	false
}

/// The wheel routine of an element: refused while the tutorial holds control or when invisible; a visible child under the pointer (or capturing)
/// is asked first and a consumed wheel makes the element answer its own consume flag without calling its handler; else the handler, which
/// consumes only by answering the boolean true.
fn element_wheel(
	routing: &Routing<'_>,
	id: ElementId,
	direction: f64,
) -> bool {
	if routing.blocked_by_lost_control(id) || !routing.is_visible(id) {
		return false;
	}
	for child in routing.children_of(id).into_iter().rev() {
		let wanted = routing.is_visible(child)
			&& (plain_rectangle_holds(routing, child, routing.pointer)
				|| routing.is_capturing(child));
		if wanted && element_wheel(routing, child, direction) {
			return routing.consumes_mouse_events(id);
		}
	}
	routing.callbacks.call(id, names::MOUSE_WHEEL, &[direction]).is_true()
}
