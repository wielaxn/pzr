//! Plan: finds the image of every sprite of the made lists.

use pz_entities::{In, Out, Res, ResMut};

use crate::ecs::handoffs::{FinishedSquares, WallsCut};
use crate::ecs::resources::phase_times::PhaseTimes;
use crate::frame::find_square_images;
use crate::sprites::SpriteLibrary;

/// The raw lists end as lists of sprites with their images, in the order they were made.
pub fn find_images(
	cut: In<WallsCut>,
	library: Res<SpriteLibrary>,
	mut times: ResMut<PhaseTimes>,
	finished: Out<FinishedSquares>,
) {
	finished.put(find_square_images(cut.take(), &library));
	times.0.lap("find images");
}
