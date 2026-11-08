//! Plan: how many squares and scene objects the picture draws.

use pz_entities::{In, Out, Res};

use crate::ecs::handoffs::{PictureFacts, SquareLists};
use crate::frame::count_drawn_objects;
use crate::sprites::SpriteLibrary;

/// Counts the squares with sprites and the scene's tile objects that have an image, for the run's manifest.
pub fn count_squares(
	squares: In<SquareLists>,
	library: Res<SpriteLibrary>,
	mut facts: Out<PictureFacts>,
) {
	facts.squares = squares.0.len();
	facts.objects_drawn = count_drawn_objects(&squares.0, &library);
}
