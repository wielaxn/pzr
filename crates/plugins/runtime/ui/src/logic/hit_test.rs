//! Where the pointer is: the helpers behind `isPointOver` and `isMouseOver` (spec/ui/element-tree.md T30 to T32).

use crate::logic::tree::UiTree;
use crate::types::element::Element;
use crate::types::element_id::ElementId;

impl UiTree {
	/// `isPointOver(sx, sy)`: the element is visible, the point is inside its absolute rectangle (the height truncated to a whole number and
	/// cut by the draw-height cap), and nothing in front of it covers the point (T32). For a root element nothing later in the root list may be
	/// over the point; for a child, no later visible sibling that consumes mouse events may hold it, and the parent must be over it too.
	pub fn is_point_over(
		&self,
		id: ElementId,
		x: f32,
		y: f32,
	) -> bool {
		let Some(element) = self.get(id) else {
			return false;
		};
		if !element.visible || !self.holds_point(id, x, y) {
			return false;
		}
		match element.parent {
			None => !self.later_roots(id).iter().any(|&later| self.is_point_over(later, x, y)),
			Some(parent) => {
				!self.later_siblings(parent, id).iter().any(|&later| self.covers_point(later, x, y))
					&& self.is_point_over(parent, x, y)
			}
		}
	}

	/// Whether the point is in the element's absolute rectangle: `0 <= local x < width` on the unrounded width and `0 <= local y < height` with the
	/// height truncated and capped by the draw-height cap (T32).
	fn holds_point(
		&self,
		id: ElementId,
		x: f32,
		y: f32,
	) -> bool {
		let Some(element) = self.get(id) else {
			return false;
		};
		let local_x = x - self.absolute_x(id) as f32;
		let local_y = y - self.absolute_y(id) as f32;
		(0.0..element.width).contains(&local_x)
			&& (0.0..effective_height(element)).contains(&local_y)
	}

	/// A later sibling that is visible, consumes mouse events and holds the point.
	fn covers_point(
		&self,
		id: ElementId,
		x: f32,
		y: f32,
	) -> bool {
		self.get(id).is_some_and(|element| element.visible && element.consume_mouse_events)
			&& self.holds_point(id, x, y)
	}

	fn later_roots(
		&self,
		id: ElementId,
	) -> Vec<ElementId> {
		match self.roots().iter().position(|&root| root == id) {
			Some(at) => self.roots()[at + 1..].to_vec(),
			None => Vec::new(),
		}
	}

	fn later_siblings(
		&self,
		parent: ElementId,
		id: ElementId,
	) -> Vec<ElementId> {
		let Some(parent) = self.get(parent) else {
			return Vec::new();
		};
		match parent.children.iter().position(|&child| child == id) {
			Some(at) => parent.children[at + 1..].to_vec(),
			None => Vec::new(),
		}
	}

	/// `UIManager.isModalVisible`: some element anywhere in the tree captures the pointer and is really visible (spec/ui/input.md I13).
	pub fn is_modal_visible(&self) -> bool {
		(0..self.element_count())
			.map(|index| ElementId(index as u32))
			.any(|id| self.get(id).is_some_and(|e| e.capture_mouse) && self.is_really_visible(id))
	}

	/// `UIManager.isForceCursorVisible`: a visible root element asks for the pointer to stay visible or has the pointer over it (I17).
	pub fn is_force_cursor_visible(
		&self,
		x: f32,
		y: f32,
	) -> bool {
		self.roots().iter().any(|&root| {
			self.get(root).is_some_and(|e| e.visible && e.force_cursor_visible)
				|| self.is_point_over(root, x, y)
		})
	}

	/// `isOverElement(x, y)`: a window point is inside the element's own rectangle, compared on the unrounded values with the upper bounds
	/// excluded and the draw-height cap in place of the height when it is set (T30).
	pub fn is_over_element(
		&self,
		id: ElementId,
		x: f32,
		y: f32,
	) -> bool {
		let Some(element) = self.get(id) else {
			return false;
		};
		let height = if element.max_draw_height >= 0 {
			element.height.min(element.max_draw_height as f32)
		} else {
			element.height
		};
		x >= element.x && x < element.x + element.width && y >= element.y && y < element.y + height
	}

	/// The x of the element as scrolled by `parent`: its x plus the parent's unrounded scroll when the parent scrolls children and the element
	/// scrolls with its parent, else just x (`getXScrolled`, T35).
	pub fn x_scrolled(
		&self,
		id: ElementId,
		parent: ElementId,
	) -> f64 {
		self.scrolled(id, parent, |e| f64::from(e.x), |p| p.x_scroll)
	}

	/// The y of the element as scrolled by `parent` (`getYScrolled`, T35).
	pub fn y_scrolled(
		&self,
		id: ElementId,
		parent: ElementId,
	) -> f64 {
		self.scrolled(id, parent, |e| f64::from(e.y), |p| p.y_scroll)
	}

	fn scrolled(
		&self,
		id: ElementId,
		parent: ElementId,
		place: fn(&Element) -> f64,
		scroll: fn(&Element) -> f64,
	) -> f64 {
		let (Some(element), Some(parent)) = (self.get(id), self.get(parent)) else {
			return 0.0;
		};
		if parent.scroll_children && element.scroll_with_parent {
			place(element) + scroll(parent)
		} else {
			place(element)
		}
	}

	/// `clampToParentX(x)`: the absolute coordinate `x` kept inside the absolute rectangle of the parent, then of each ancestor in turn; with no
	/// parent it is unchanged (T25).
	pub fn clamp_to_parent_x(
		&self,
		id: ElementId,
		x: i32,
	) -> i32 {
		self.clamp_to_parent(id, x, |tree, e| {
			(tree.absolute_x(e), tree.get(e).map_or(0.0, |p| p.width))
		})
	}

	/// `clampToParentY(y)` (T25).
	pub fn clamp_to_parent_y(
		&self,
		id: ElementId,
		y: i32,
	) -> i32 {
		self.clamp_to_parent(id, y, |tree, e| {
			(tree.absolute_y(e), tree.get(e).map_or(0.0, |p| p.height))
		})
	}

	fn clamp_to_parent(
		&self,
		id: ElementId,
		value: i32,
		extent: fn(&UiTree, ElementId) -> (i32, f32),
	) -> i32 {
		let Some(parent) = self.get(id).and_then(|e| e.parent) else {
			return value;
		};
		let (start, length) = extent(self, parent);
		let end = start + length as i32;
		self.clamp_to_parent(parent, value.clamp(start, end.max(start)), extent)
	}
}

/// The height the element counts as in a hit test: whole pixels, cut by the draw-height cap when there is one (T12b, T32).
fn effective_height(element: &Element) -> f32 {
	let height = element.height as i32;
	let capped = if element.max_draw_height >= 0 {
		height.min(element.max_draw_height)
	} else {
		height
	};
	capped as f32
}

#[cfg(test)]
mod tests {
	use super::*;

	fn two_roots() -> (UiTree, ElementId, ElementId) {
		let mut tree = UiTree::new();
		let (back, front) = (tree.create("UIElement", None), tree.create("UIElement", None));
		for id in [back, front] {
			let e = tree.get_mut(id).unwrap();
			(e.width, e.height) = (100.0, 100.0);
		}
		tree.get_mut(front).unwrap().x = 50.0;
		tree.set_roots(vec![back, front]);
		(tree, back, front)
	}

	#[test]
	fn a_root_in_front_hides_the_one_behind_where_they_overlap() {
		let (tree, back, front) = two_roots();
		assert!(tree.is_point_over(back, 10.0, 10.0));
		assert!(!tree.is_point_over(back, 60.0, 10.0));
		assert!(tree.is_point_over(front, 60.0, 10.0));
	}

	#[test]
	fn the_last_pixel_is_outside_and_the_first_inside() {
		let (tree, _, front) = two_roots();
		assert!(tree.is_point_over(front, 50.0, 0.0));
		assert!(!tree.is_point_over(front, 150.0, 0.0));
		assert!(!tree.is_point_over(front, 49.0, 0.0));
	}

	#[test]
	fn the_draw_height_cap_limits_the_hit_area() {
		let (mut tree, back, _) = two_roots();
		tree.get_mut(back).unwrap().max_draw_height = 40;
		assert!(tree.is_point_over(back, 10.0, 39.0));
		assert!(!tree.is_point_over(back, 10.0, 41.0));
	}

	#[test]
	fn a_consuming_sibling_in_front_hides_a_child_but_a_passive_one_does_not() {
		let mut tree = UiTree::new();
		let (parent, below, above) = (
			tree.create("UIElement", None),
			tree.create("UIElement", None),
			tree.create("UIElement", None),
		);
		tree.add_child(parent, below);
		tree.add_child(parent, above);
		tree.set_roots(vec![parent]);
		assert!(!tree.is_point_over(below, 10.0, 10.0));
		tree.get_mut(above).unwrap().consume_mouse_events = false;
		assert!(tree.is_point_over(below, 10.0, 10.0));
	}

	#[test]
	fn clamping_keeps_a_coordinate_inside_the_parent() {
		let mut tree = UiTree::new();
		let (parent, child) = (tree.create("UIElement", None), tree.create("UIElement", None));
		tree.add_child(parent, child);
		let p = tree.get_mut(parent).unwrap();
		(p.x, p.width) = (100.0, 50.0);
		assert_eq!(tree.clamp_to_parent_x(child, 20), 100);
		assert_eq!(tree.clamp_to_parent_x(child, 500), 150);
		assert_eq!(tree.clamp_to_parent_x(parent, 20), 20);
	}
}
