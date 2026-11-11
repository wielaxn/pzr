//! Extract: the sky of the picture, from the climate numbers the player holds (`spec/render/lighting-sky.md` LS1 to LS3).

use pz_entities::{Out, Res};

use crate::ecs::handoffs::SkyLight;
use crate::ecs::resources::context::RenderContext;
use crate::ecs::resources::request::RenderRequest;
use crate::lighting::sky::sky_colours_of;

/// The colour every open square is lit with this picture.
pub fn work_out_sky_light(
	request: Res<RenderRequest>,
	context: Res<RenderContext>,
	mut sky: Out<SkyLight>,
) {
	sky.0 = Some(sky_colours_of(&request.current().shot, &context.rules));
}
