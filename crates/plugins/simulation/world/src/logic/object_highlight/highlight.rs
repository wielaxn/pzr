//! One object of the map with a highlight or an outline set.

use crate::view::SquarePos;

/// The outline a script asks for round an object: the colour it set (red, green, blue, alpha, each 0 to 1) and whether the object's attached and overlay sprites are
/// part of the outlined shape.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OutlineLook {
	pub rgba: [f32; 4],
	pub attached: bool,
}

/// How a highlighted thing is drawn: the colour and strength its sprites are tinted with, and the outline round it. Either may be absent.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct HighlightLook {
	/// The highlight colour: red, green, blue and the strength (alpha) of the tint, each 0 to 1.
	pub tint: Option<[f32; 4]>,
	pub outline: Option<OutlineLook>,
}

/// An object of the map that is drawn highlighted or outlined: its square, its place in the square's list and how it is drawn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ObjectHighlight {
	pub pos: SquarePos,
	/// The object's place in its square's list.
	pub index: usize,
	pub look: HighlightLook,
}
