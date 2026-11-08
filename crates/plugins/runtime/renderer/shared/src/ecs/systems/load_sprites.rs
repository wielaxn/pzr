//! Plan: loads the images of the sprites of the made lists.

use pz_entities::{In, Out, ResMut};

use crate::ecs::handoffs::{RawSquares, SquaresLoaded};
use crate::ecs::resources::phase_times::PhaseTimes;
use crate::frame::load_square_sprites;
use crate::sprites::SpriteLibrary;

/// Reads the sprite pictures the made lists name from the packs, once each.
pub fn load_sprites(
	raws: In<RawSquares>,
	mut library: ResMut<SpriteLibrary>,
	mut times: ResMut<PhaseTimes>,
	loaded: Out<SquaresLoaded>,
) {
	let raws = raws.take();
	load_square_sprites(&raws, &mut library);
	times.0.lap("load sprites");
	loaded.put(raws);
}
