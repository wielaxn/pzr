//! The element routines for the left and right mouse buttons: press, release and the "outside" calls to elements the click missed
//! (spec/ui/input.md I5 to I9, I12).

use super::callbacks::names;
use super::double_click::is_double_click;
use super::routing::Routing;
use crate::types::click_mark::ClickMark;
use crate::types::element_id::ElementId;

/// The two buttons that have element routines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
	Left,
	Right,
}

/// What a button does on an element's table: the names of its four callbacks.
struct Callbacks {
	down: &'static str,
	down_outside: &'static str,
	up: &'static str,
	up_outside: &'static str,
}

impl Side {
	fn callbacks(self) -> Callbacks {
		match self {
			Side::Left => Callbacks {
				down: names::MOUSE_DOWN,
				down_outside: names::MOUSE_DOWN_OUTSIDE,
				up: names::MOUSE_UP,
				up_outside: names::MOUSE_UP_OUTSIDE,
			},
			Side::Right => Callbacks {
				down: names::RIGHT_MOUSE_DOWN,
				down_outside: names::RIGHT_MOUSE_DOWN_OUTSIDE,
				up: names::RIGHT_MOUSE_UP,
				up_outside: names::RIGHT_MOUSE_UP_OUTSIDE,
			},
		}
	}

	/// What a handler that answers nothing counts as: the left buttons follow the element's consume flag, the right ones always consume (I9).
	fn consumes_when_nothing(
		self,
		routing: &Routing<'_>,
		id: ElementId,
	) -> bool {
		match self {
			Side::Left => routing.consumes_mouse_events(id),
			Side::Right => true,
		}
	}
}

/// Whether `(x, y)` in the parent's coordinates is on the child: strictly inside on a left press, at or inside the top-left edge otherwise;
/// a capturing child is always hit (spec/ui/element-tree.md T31).
fn child_is_hit(
	routing: &Routing<'_>,
	parent: ElementId,
	child: ElementId,
	point: (f32, f32),
	strict: bool,
) -> bool {
	if routing.is_capturing(child) {
		return true;
	}
	let (cx, cy) = routing.scrolled_place(parent, child);
	let (width, height) = routing.size_of(child);
	let (x, y) = (f64::from(point.0), f64::from(point.1));
	let past_start = if strict {
		x > cx && y > cy
	} else {
		x >= cx && y >= cy
	};
	past_start && x < cx + width && y < cy + height
}

/// The position handed to a child's routine: the parent's, minus the child's scrolled place cut toward zero.
fn in_child(
	routing: &Routing<'_>,
	parent: ElementId,
	child: ElementId,
	point: (f32, f32),
) -> (f32, f32) {
	let (cx, cy) = routing.scrolled_place(parent, child);
	(point.0 - cx.trunc() as f32, point.1 - cy.trunc() as f32)
}

/// The arguments of a table callback: the position shifted by the element's own scroll.
fn scrolled_arguments(
	routing: &Routing<'_>,
	id: ElementId,
	point: (f32, f32),
) -> [f64; 2] {
	let (scroll_x, scroll_y) = routing.scroll_of(id);
	[f64::from(point.0) - scroll_x, f64::from(point.1) - scroll_y]
}

/// The press of the left button on an element, `point` relative to it: a double click, else the focus call, the children front to back, and
/// the element's own handler (spec/ui/input.md I5, I12). True when the press was consumed.
pub fn left_down(
	routing: &Routing<'_>,
	id: ElementId,
	point: (f32, f32),
) -> bool {
	if let Some(taken) = routing.callbacks.replaced_left_down(id, point.0, point.1) {
		return taken;
	}
	if double_click_pending(routing, id, point) {
		clear_mark(routing, id);
		return double_click(routing, id, point);
	}
	record_click(routing, id, point);
	if routing.refused_by_cap(id, point.1) || !routing.is_visible(id) {
		return false;
	}
	let arguments = scrolled_arguments(routing, id, point);
	if routing.callbacks.has(id, names::FOCUS) {
		routing.callbacks.call(id, names::FOCUS, &arguments);
	}
	press_children(routing, id, point, Side::Left)
		|| own_press(routing, id, &arguments, Side::Left, false)
}

/// The press of the right button: as the left one without the focus call, the click mark and the double click, a hit at the top-left edge
/// too, and a handler that answers nothing consumes (I7).
pub fn right_down(
	routing: &Routing<'_>,
	id: ElementId,
	point: (f32, f32),
) -> bool {
	if !routing.is_visible(id) || routing.refused_by_cap(id, point.1) {
		return false;
	}
	let arguments = scrolled_arguments(routing, id, point);
	press_children(routing, id, point, Side::Right)
		|| own_press(routing, id, &arguments, Side::Right, false)
}

/// The release of the left button on an element (I6). True when it was consumed.
pub fn left_up(
	routing: &Routing<'_>,
	id: ElementId,
	point: (f32, f32),
) -> bool {
	let consumed = release(routing, id, point, Side::Left);
	consumed || routing.callbacks.always_consumes_left_up(id)
}

/// The release of the right button (I7).
pub fn right_up(
	routing: &Routing<'_>,
	id: ElementId,
	point: (f32, f32),
) -> bool {
	release(routing, id, point, Side::Right)
}

/// Whether an earlier click on the element makes this press a double click and the element has a handler for it.
fn double_click_pending(
	routing: &Routing<'_>,
	id: ElementId,
	point: (f32, f32),
) -> bool {
	let Some(mark) = routing.tree.borrow().get(id).and_then(|e| e.click_mark) else {
		return false;
	};
	let close = is_double_click(mark.x, mark.y, point.0, point.1, routing.now_ms - mark.time_ms);
	close && routing.callbacks.has(id, names::DOUBLE_CLICK)
}

fn clear_mark(
	routing: &Routing<'_>,
	id: ElementId,
) {
	if let Some(element) = routing.tree.borrow_mut().get_mut(id) {
		element.click_mark = None;
	}
}

fn record_click(
	routing: &Routing<'_>,
	id: ElementId,
	point: (f32, f32),
) {
	if let Some(element) = routing.tree.borrow_mut().get_mut(id) {
		element.click_mark = Some(ClickMark {
			x: point.0,
			y: point.1,
			time_ms: routing.now_ms,
		});
	}
}

/// The second press of a double click: the handler is called and the press is consumed whatever it answers. The draw-height cap is compared
/// with the element's own y, not the position of the click (I12).
fn double_click(
	routing: &Routing<'_>,
	id: ElementId,
	point: (f32, f32),
) -> bool {
	let own_y = routing.tree.borrow().get(id).map_or(0.0, |e| e.y);
	if routing.refused_by_cap(id, own_y) || !routing.is_visible(id) {
		return false;
	}
	let arguments = scrolled_arguments(routing, id, point);
	routing.callbacks.call(id, names::DOUBLE_CLICK, &arguments);
	true
}

/// The children of a pressed element, front to back: the first one hit takes the press; every other child that has an outside handler gets
/// it, in the parent's coordinates and with none of its own children visited (I5 step 6). True when a child consumed the press.
fn press_children(
	routing: &Routing<'_>,
	id: ElementId,
	point: (f32, f32),
	side: Side,
) -> bool {
	let strict = side == Side::Left;
	let arguments = scrolled_arguments(routing, id, point);
	let outside = side.callbacks().down_outside;
	let mut consumed = false;
	for child in routing.children_of(id).into_iter().rev() {
		if !consumed && child_is_hit(routing, id, child, point, strict) {
			let taken = child_press(routing, id, child, point, side);
			consumed = consumed || taken;
		} else if routing.callbacks.has(child, outside) {
			routing.callbacks.call(child, outside, &arguments);
		}
	}
	if consumed {
		routing.callbacks.call(id, outside, &arguments);
	}
	consumed
}

fn child_press(
	routing: &Routing<'_>,
	parent: ElementId,
	child: ElementId,
	point: (f32, f32),
	side: Side,
) -> bool {
	let inside = in_child(routing, parent, child, point);
	match side {
		Side::Left => left_down(routing, child, inside),
		Side::Right => right_down(routing, child, inside),
	}
}

/// The element's own handler for a press no child took (I5 step 7). `released` selects the release callback.
fn own_press(
	routing: &Routing<'_>,
	id: ElementId,
	arguments: &[f64; 2],
	side: Side,
	released: bool,
) -> bool {
	let callbacks = side.callbacks();
	let name = if released {
		callbacks.up
	} else {
		callbacks.down
	};
	routing.callbacks.call(id, name, arguments).consumed(side.consumes_when_nothing(routing, id))
}

/// The release routine of a button: the children, then the element's own handler (I6).
fn release(
	routing: &Routing<'_>,
	id: ElementId,
	point: (f32, f32),
	side: Side,
) -> bool {
	if !routing.is_visible(id) || routing.refused_by_cap(id, point.1) {
		return false;
	}
	let arguments = scrolled_arguments(routing, id, point);
	let mut consumed = false;
	for child in routing.children_of(id).into_iter().rev() {
		let inside = in_child(routing, id, child, point);
		let hit = !consumed && child_is_hit(routing, id, child, point, false);
		if hit {
			let taken = child_release(routing, child, inside, side);
			consumed = consumed || taken;
		} else {
			outside(routing, child, inside, Outside::of(side, Phase::Up));
		}
	}
	let callbacks = side.callbacks();
	if consumed {
		routing.callbacks.call(id, callbacks.up_outside, &arguments);
		return true;
	}
	own_press(routing, id, &arguments, side, true)
}

fn child_release(
	routing: &Routing<'_>,
	child: ElementId,
	point: (f32, f32),
	side: Side,
) -> bool {
	match side {
		Side::Left => left_up(routing, child, point),
		Side::Right => right_up(routing, child, point),
	}
}

/// Whether an outside routine is for a press or a release.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
	Down,
	Up,
}

/// Which outside routine runs: the callback it calls and whether the child offsets include the parent's scroll (the left press's do not, I8).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Outside {
	side: Side,
	phase: Phase,
}

impl Outside {
	pub fn of(
		side: Side,
		phase: Phase,
	) -> Outside {
		Outside {
			side,
			phase,
		}
	}

	fn callback(self) -> &'static str {
		let callbacks = self.side.callbacks();
		match self.phase {
			Phase::Down => callbacks.down_outside,
			Phase::Up => callbacks.up_outside,
		}
	}

	fn ignores_scroll_in_children(self) -> bool {
		self == Outside::of(Side::Left, Phase::Down)
	}
}

/// The outside routine of an element the click missed: its own outside handler, then every child, visible or not, last to first, with the
/// position relative to that child (I8).
pub fn outside(
	routing: &Routing<'_>,
	id: ElementId,
	point: (f32, f32),
	kind: Outside,
) {
	let arguments = scrolled_arguments(routing, id, point);
	routing.callbacks.call(id, kind.callback(), &arguments);
	for child in routing.children_of(id).into_iter().rev() {
		let place = child_place_for(routing, id, child, kind);
		outside(routing, child, (point.0 - place.0, point.1 - place.1), kind);
	}
}

fn child_place_for(
	routing: &Routing<'_>,
	parent: ElementId,
	child: ElementId,
	kind: Outside,
) -> (f32, f32) {
	if kind.ignores_scroll_in_children() {
		let tree = routing.tree.borrow();
		return tree.get(child).map_or((0.0, 0.0), |e| (e.x.trunc(), e.y.trunc()));
	}
	let (cx, cy) = routing.scrolled_place(parent, child);
	(cx.trunc() as f32, cy.trunc() as f32)
}
