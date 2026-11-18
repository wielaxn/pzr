//! One item lying on a square.

use pz_world::HighlightLook;

/// A floor item as the picture needs it: the square, the place inside it and the turn.
#[derive(Debug, Clone, PartialEq)]
pub struct FloorItem {
	/// The square's column, row and level.
	pub square: (i32, i32, i32),
	/// The item's full type (`Base.Paperwork`).
	pub full_type: String,
	/// The place inside the square, each 0 to 1 (items-on-surfaces.md I2).
	pub offset: (f64, f64),
	/// The height above the square's floor in levels (I2, I3).
	pub height: f64,
	/// The item's own turn about the vertical axis, in degrees.
	pub turn_degrees: f64,
	// pzr:dev D1551 an item drawn as a 3D model is not tinted when highlighted, only one drawn as a flat picture
	/// The item is highlighted or outlined: how its picture is drawn.
	pub highlight: Option<HighlightLook>,
}
