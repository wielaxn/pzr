//! Plan: loads the images of the sprites of the made lists.

use pz_entities::{In, Out, Res, ResMut};

use crate::ecs::handoffs::{RawSquares, SquaresLoaded};
use crate::ecs::resources::context::RenderContext;
use crate::ecs::resources::item_models::ItemModelCache;
use crate::ecs::resources::phase_times::PhaseTimes;
use crate::floor_items::draw_item_pictures;
use crate::frame::{floor_item_names, load_square_sprites};
use crate::sprites::SpriteLibrary;

/// Reads the sprite pictures the made lists name from the packs, once each, and draws the pictures of the floor items they name from their models.
pub fn load_sprites(
	raws: In<RawSquares>,
	context: Res<RenderContext>,
	mut library: ResMut<SpriteLibrary>,
	mut models: ResMut<ItemModelCache>,
	mut times: ResMut<PhaseTimes>,
	loaded: Out<SquaresLoaded>,
) {
	let raws = raws.take();
	let items = floor_item_names(&raws);
	if !items.is_empty() {
		draw_item_pictures(
			items.iter().map(String::as_str),
			&mut library,
			context.tables.item_looks(),
			&mut models.0,
			context.tables.install(),
		);
	}
	load_square_sprites(&raws, &mut library);
	times.0.lap("load sprites");
	loaded.put(raws);
}
