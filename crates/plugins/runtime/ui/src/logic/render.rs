//! The render order of an element and of the root list (spec/ui/element-tree.md T22, T23): which callbacks run, in which order. The pictures
//! themselves are the drawing step's.

use std::cell::RefCell;

use crate::logic::tree::UiTree;
use crate::types::element::Element;
use crate::types::element_callbacks::ElementCallbacks;
use crate::types::element_id::ElementId;

/// Renders the root elements the root render draws, in list order (T22): those with default drawing on that do not follow the game world,
/// and, while the tutorial holds the player's control, only those that ignore its loss.
pub fn render_roots(
	tree: &RefCell<UiTree>,
	control_is_lost: bool,
	callbacks: &dyn ElementCallbacks,
) {
	let roots = tree.borrow().roots().to_vec();
	for root in roots {
		if is_drawn_by_the_root_render(tree, root, control_is_lost) {
			render_element(tree, root, callbacks);
		}
	}
}

fn is_drawn_by_the_root_render(
	tree: &RefCell<UiTree>,
	id: ElementId,
	control_is_lost: bool,
) -> bool {
	tree.borrow().get(id).is_some_and(|element| {
		element.default_draw
			&& !element.follow_game_world
			&& (element.ignore_loss_of_control || !control_is_lost)
	})
}

/// Renders one element: nothing when it is disabled or invisible or when its parent skips it; else its `prerender`, each child, then its
/// own `render` (T23).
pub fn render_element(
	tree: &RefCell<UiTree>,
	id: ElementId,
	callbacks: &dyn ElementCallbacks,
) {
	if !is_rendered(&tree.borrow(), id) {
		return;
	}
	callbacks.prerender(id);
	let children = tree.borrow().children_of(id);
	for child in children {
		render_element(tree, child, callbacks);
	}
	callbacks.render(id);
}

/// T23 (1) and (2) after the enabled and visible test.
fn is_rendered(
	tree: &UiTree,
	id: ElementId,
) -> bool {
	let Some(element) = tree.get(id) else {
		return false;
	};
	if !element.enabled || !element.visible {
		return false;
	}
	let Some(parent) = element.parent.and_then(|p| tree.get(p)) else {
		return true;
	};
	!skipped_by_draw_height_cap(parent, element)
		&& !skipped_as_clipped_child(tree, parent, element, id)
}

/// T23 (1): the parent's draw-height cap is set and is not above the element's y.
fn skipped_by_draw_height_cap(
	parent: &Element,
	element: &Element,
) -> bool {
	parent.max_draw_height >= 0 && f64::from(parent.max_draw_height) <= f64::from(element.y)
}

/// T23 (2): the parent does not render clipped children and the element's absolute vertical range does not meet the parent's.
fn skipped_as_clipped_child(
	tree: &UiTree,
	parent: &Element,
	element: &Element,
	id: ElementId,
) -> bool {
	if parent.render_clipped_children {
		return false;
	}
	let Some(parent_id) = element.parent else {
		return false;
	};
	let top = tree.absolute_y(id);
	let bottom = top + element.height as i32;
	let parent_top = tree.absolute_y(parent_id);
	let parent_bottom = parent_top + parent.height as i32;
	bottom < parent_top || top > parent_bottom
}

#[cfg(test)]
mod tests {
	use std::cell::RefCell as Cell;

	use super::*;

	#[derive(Default)]
	struct Order(Cell<Vec<String>>);

	impl ElementCallbacks for Order {
		fn update(
			&self,
			_: ElementId,
		) {
		}
		fn on_resize(
			&self,
			_: ElementId,
			_: f32,
			_: f32,
		) {
		}
		fn prerender(
			&self,
			id: ElementId,
		) {
			self.0.borrow_mut().push(format!("pre{}", id.0));
		}
		fn render(
			&self,
			id: ElementId,
		) {
			self.0.borrow_mut().push(format!("render{}", id.0));
		}
	}

	#[test]
	fn an_element_draws_its_prerender_then_each_child_then_its_render() {
		let mut tree = UiTree::new();
		let (parent, first, second) = (
			tree.create("UIElement", None),
			tree.create("UIElement", None),
			tree.create("UIElement", None),
		);
		tree.add_child(parent, first);
		tree.add_child(parent, second);
		tree.set_roots(vec![parent]);
		let tree = RefCell::new(tree);
		let order = Order::default();
		render_roots(&tree, false, &order);
		assert_eq!(*order.0.borrow(), ["pre0", "pre1", "render1", "pre2", "render2", "render0"]);
	}

	#[test]
	fn an_invisible_or_disabled_element_and_its_children_are_not_rendered() {
		let mut tree = UiTree::new();
		let (hidden, child, off) = (
			tree.create("UIElement", None),
			tree.create("UIElement", None),
			tree.create("UIElement", None),
		);
		tree.add_child(hidden, child);
		tree.get_mut(hidden).unwrap().visible = false;
		tree.get_mut(off).unwrap().enabled = false;
		tree.set_roots(vec![hidden, off]);
		let tree = RefCell::new(tree);
		let order = Order::default();
		render_roots(&tree, false, &order);
		assert!(order.0.borrow().is_empty());
	}

	#[test]
	fn a_child_below_the_draw_height_cap_of_its_parent_is_skipped() {
		let mut tree = UiTree::new();
		let (parent, near, far) = (
			tree.create("UIElement", None),
			tree.create("UIElement", None),
			tree.create("UIElement", None),
		);
		tree.add_child(parent, near);
		tree.add_child(parent, far);
		tree.get_mut(parent).unwrap().max_draw_height = 100;
		tree.get_mut(near).unwrap().y = 10.0;
		tree.get_mut(far).unwrap().y = 120.0;
		tree.set_roots(vec![parent]);
		let tree = RefCell::new(tree);
		let order = Order::default();
		render_roots(&tree, false, &order);
		assert_eq!(*order.0.borrow(), ["pre0", "pre1", "render1", "render0"]);
	}

	#[test]
	fn while_control_is_lost_only_elements_that_ignore_it_are_drawn() {
		let mut tree = UiTree::new();
		let (plain, ignoring) = (tree.create("UIElement", None), tree.create("UIElement", None));
		tree.get_mut(ignoring).unwrap().ignore_loss_of_control = true;
		tree.set_roots(vec![plain, ignoring]);
		let tree = RefCell::new(tree);
		let order = Order::default();
		render_roots(&tree, true, &order);
		assert_eq!(*order.0.borrow(), ["pre1", "render1"]);
	}
}
