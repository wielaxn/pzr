use pz_ui::PixelRect;

/// What one level of the clip is: a rectangle, or a rectangle whose pixels count as inside where the circle picture has alpha above 0
/// (spec/ui/drawing.md D30).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClipShape {
	Rectangle(PixelRect),
	Circle(PixelRect),
}

impl ClipShape {
	/// The box the shape covers.
	pub fn area(&self) -> PixelRect {
		match self {
			ClipShape::Rectangle(area) | ClipShape::Circle(area) => *area,
		}
	}
}
