//! Plan: finds the image of every sprite of the plain lists that were not kept.

use pz_entities::{In, Out, Res, ResMut};

use crate::ecs::handoffs::{MissingDoorsRepainted, MissingFinished};
use crate::ecs::resources::phase_times::PhaseTimes;
use crate::frame::find_square_images;
use crate::sprites::SpriteLibrary;

/// The raw plain lists end as lists of sprites with their images, in the order of their chunks.
pub fn find_missing_images(
	repainted: In<MissingDoorsRepainted>,
	library: Res<SpriteLibrary>,
	mut times: ResMut<PhaseTimes>,
	finished: Out<MissingFinished>,
) {
	if !repainted.is_made() {
		return;
	}
	finished.put(find_square_images(repainted.take(), &library));
	times.0.lap("find missing images");
}
