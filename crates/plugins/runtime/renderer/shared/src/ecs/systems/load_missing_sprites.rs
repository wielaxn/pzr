//! Plan: loads the images of the sprites of the plain lists that were not kept.

use pz_entities::{In, Out, ResMut};

use crate::ecs::handoffs::{MissingLoaded, MissingRaws};
use crate::ecs::resources::phase_times::PhaseTimes;
use crate::frame::load_square_sprites;
use crate::sprites::SpriteLibrary;

/// Reads the sprite pictures the missing plain lists name from the packs, once each.
pub fn load_missing_sprites(
	raws: In<MissingRaws>,
	mut library: ResMut<SpriteLibrary>,
	mut times: ResMut<PhaseTimes>,
	loaded: Out<MissingLoaded>,
) {
	if !raws.is_made() {
		return;
	}
	let raws = raws.take();
	load_square_sprites(&raws, &mut library);
	times.0.lap("load missing sprites");
	loaded.put(raws);
}
