//! Canvas: the draws of the picture.

use pz_entities::{In, Out, Res, ResMut};

use crate::ecs::handoffs::{
	AtlasPlaced, DrawnFrame, PlacedSprites, Setup, SpriteMap, SpritesToDraw,
};
use crate::ecs::resources::context::RenderContext;
use crate::ecs::resources::phase_times::PhaseTimes;
use crate::frame::{DepthRules, make_draws};

/// The sprites in drawing order with their place in the atlas and their depth.
// The scheduler takes a system's inputs as parameters (up to eight), so the count follows what the one job reads.
#[allow(clippy::too_many_arguments)]
pub fn make_frame_draws(
	to_draw: In<SpritesToDraw>,
	placed: In<PlacedSprites>,
	setup: In<Setup>,
	map: In<SpriteMap>,
	packed: In<AtlasPlaced>,
	context: Res<RenderContext>,
	mut times: ResMut<PhaseTimes>,
	drawn: Out<DrawnFrame>,
) {
	if !packed.is_made() {
		return;
	}
	let sprites: Vec<_> = to_draw.0.iter().map(|&at| &placed.sprites[at]).collect();
	let setup = setup.value();
	let references = map.with(|map| map.references);
	let mut made = make_draws(
		&sprites,
		packed.take(),
		&setup.world_camera,
		setup.window,
		&DepthRules::of(&context.rules),
		references,
	);
	made.tree_mask = context.tree_mask.clone();
	drawn.put(made);
	times.0.lap("atlas and draws");
}
