use crate::logic::draw::cut::cut;

/// Where the element a draw call is made on stands: its absolute position (cut at every level of the parent chain), its own scroll offsets
/// and its own visible flag (spec/ui/drawing.md D1, D2, D4).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ElementPlace {
	pub x: i32,
	pub y: i32,
	pub scroll_x: f64,
	pub scroll_y: f64,
	pub visible: bool,
}

impl ElementPlace {
	/// An element at the origin that is visible and has not scrolled, for the draws that belong to no element.
	pub const WINDOW: ElementPlace = ElementPlace {
		x: 0,
		y: 0,
		scroll_x: 0.0,
		scroll_y: 0.0,
		visible: true,
	};

	/// The point of a draw call in window pixels, cut to whole pixels: the call's own position plus the element's absolute position and its
	/// own scroll (D2).
	pub fn cut_point(
		&self,
		x: f64,
		y: f64,
	) -> (i32, i32) {
		(cut(x + f64::from(self.x) + self.scroll_x), cut(y + f64::from(self.y) + self.scroll_y))
	}

	/// The same point with the fractions kept.
	pub fn exact_point(
		&self,
		x: f64,
		y: f64,
	) -> (f64, f64) {
		(x + f64::from(self.x) + self.scroll_x, y + f64::from(self.y) + self.scroll_y)
	}

	/// The call's own position plus the element's absolute position, without the scroll (the calls that ignore it: D24, D30).
	pub fn without_scroll(
		&self,
		x: f64,
		y: f64,
	) -> (f64, f64) {
		(x + f64::from(self.x), y + f64::from(self.y))
	}
}
