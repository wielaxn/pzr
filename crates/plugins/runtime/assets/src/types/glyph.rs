/// One character of a bitmap font: its rectangle on the page and how it is placed (spec/ui/fonts-and-text.md F8, F11).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Glyph {
	pub x: i32,
	pub y: i32,
	pub width: i32,
	pub height: i32,
	pub x_offset: i32,
	pub y_offset: i32,
	pub x_advance: i32,
	/// The page the glyph's rectangle is on.
	pub page: usize,
}
