//! Plan: where each sprite of the squares lands in the picture.

use pz_entities::{In, Out, Res, ResMut};

use crate::ecs::handoffs::{PlacedSprites, Setup, SquareLists};
use crate::ecs::resources::context::RenderContext;
use crate::ecs::resources::phase_times::PhaseTimes;
use crate::ecs::resources::request::RenderRequest;
use crate::frame::place_sprites;

/// Places the sprites of the squares in square order: their rectangles, light, fade and pass.
pub fn place_window_sprites(
	squares: In<SquareLists>,
	setup: In<Setup>,
	request: Res<RenderRequest>,
	context: Res<RenderContext>,
	mut times: ResMut<PhaseTimes>,
	mut placed: Out<PlacedSprites>,
) {
	let setup = setup.value();
	let PlacedSprites {
		sprites,
		missing,
	} = &mut *placed;
	*sprites = place_sprites(
		&squares.0,
		&setup.world_camera,
		&setup.viewpoint,
		request.current().shot.lighting_is_off(),
		&context.rules,
		missing,
	);
	times.0.lap("place sprites");
}
