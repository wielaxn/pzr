/// A rectangle in whole window pixels, x to the right and y downwards from the top-left corner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PixelRect {
	pub x: i32,
	pub y: i32,
	pub width: i32,
	pub height: i32,
}
