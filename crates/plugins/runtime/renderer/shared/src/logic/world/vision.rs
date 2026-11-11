//! Where the player stands and which way he faces: the point the cut-away rules, the tree fade and the field of view read.
//!
//! The field of view itself, the squares the player can see and has seen, is the vision plugin's work (`pz-vision`, spec `spec/render/vision.md`)
//! and the renderer's memory of them is `lighting::SeenSquares`.

use crate::scene::Facing;

/// The player's place and facing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Viewpoint {
	pub x: f64,
	pub y: f64,
	/// The level the player stands on.
	pub level: i32,
	pub facing: Facing,
}
