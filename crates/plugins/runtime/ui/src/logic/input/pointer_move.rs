//! Routing of pointer movement through the root list and the tree (spec/ui/input.md I14, I15).

use super::callbacks::names;
use super::routing::Routing;
use crate::types::element_id::ElementId;

/// Whether the absolute rectangle of an element holds the point: lower edges included, upper edges excluded, no draw-height cap.
pub(super) fn plain_rectangle_holds(
	routing: &Routing<'_>,
	id: ElementId,
	point: (f32, f32),
) -> bool {
	let tree = routing.tree.borrow();
	let Some(element) = tree.get(id) else {
		return false;
	};
	let (left, top) = (tree.absolute_x(id) as f32, tree.absolute_y(id) as f32);
	point.0 >= left
		&& point.0 < left + element.width
		&& point.1 >= top
		&& point.1 < top + element.height
}

/// Routes the movement of the pointer by `delta` to the root elements front to back: an element the pointer is off, and that is not capturing,
/// is told by the outside routine even behind a consumer; the others get the move until one consumes it. Returns whether a root consumed it.
pub fn route_move(
	routing: &Routing<'_>,
	delta: (f32, f32),
) -> bool {
	let roots = routing.tree.borrow().roots().to_vec();
	let mut consumed = false;
	for &root in roots.iter().rev() {
		if !routing.is_visible(root) || routing.blocked_by_lost_control(root) {
			continue;
		}
		let off =
			!plain_rectangle_holds(routing, root, routing.pointer) && !routing.is_capturing(root);
		if off {
			move_outside(routing, root, delta);
		} else if !consumed {
			consumed = element_move(routing, root, delta);
		}
	}
	consumed
}

/// The move routine of one element (I15): refused when a cap is at or below the pointer, else its own handler, then the visible children
/// last to first. Answers false only when nothing consumed and the element does not consume mouse events itself.
fn element_move(
	routing: &Routing<'_>,
	id: ElementId,
	delta: (f32, f32),
) -> bool {
	if !routing.is_visible(id) || refused_by_caps(routing, id) {
		return false;
	}
	let arguments = [f64::from(delta.0), f64::from(delta.1)];
	routing.callbacks.call(id, names::MOUSE_MOVE, &arguments);
	let mut consumed = false;
	for child in routing.children_of(id).into_iter().rev() {
		if !routing.is_visible(child) {
			continue;
		}
		let off =
			!plain_rectangle_holds(routing, child, routing.pointer) && !routing.is_capturing(child);
		if off {
			move_outside(routing, child, delta);
		} else if !consumed || routing.is_capturing(child) {
			consumed = element_move(routing, child, delta) || consumed;
		}
	}
	consumed || routing.consumes_mouse_events(id)
}

/// The caps that refuse a move: the parent's cap at or below this element's y, or the element's own at or below the pointer's y inside it.
fn refused_by_caps(
	routing: &Routing<'_>,
	id: ElementId,
) -> bool {
	let tree = routing.tree.borrow();
	let Some(element) = tree.get(id) else {
		return true;
	};
	let parent_cap =
		element.parent.and_then(|p| tree.get(p)).map(|p| (p.max_draw_height, element.y));
	let parent_refuses =
		parent_cap.is_some_and(|(cap, y)| cap >= 0 && f64::from(cap) <= f64::from(y));
	let inner_y = routing.pointer.1 - tree.absolute_y(id) as f32;
	let own_refuses =
		element.max_draw_height >= 0 && f64::from(element.max_draw_height) <= f64::from(inner_y);
	parent_refuses || own_refuses
}

/// The move-outside routine: the handler of the element, then its visible children.
fn move_outside(
	routing: &Routing<'_>,
	id: ElementId,
	delta: (f32, f32),
) {
	routing.callbacks.call(
		id,
		names::MOUSE_MOVE_OUTSIDE,
		&[f64::from(delta.0), f64::from(delta.1)],
	);
	for child in routing.children_of(id).into_iter().rev() {
		if routing.is_visible(child) {
			move_outside(routing, child, delta);
		}
	}
}
