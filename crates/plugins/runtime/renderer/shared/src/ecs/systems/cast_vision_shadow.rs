//! Plan: the vision polygon of the picture (`spec/render/vision-darkening.md` VD7).

use pz_entities::{In, Out, Res, ResMut};
use pz_world::SquareArea;

use crate::ecs::handoffs::{Setup, VisionShadowMade, WindowArea};
use crate::ecs::resources::context::RenderContext;
use crate::ecs::resources::phase_times::PhaseTimes;
use crate::ecs::resources::request::RenderRequest;
use crate::ecs::resources::snapshot::Snapshot;
use crate::lighting::vision_shadow::{
	ALPHA_PER_OPACITY_STEP, Cone, DEFAULT_VIEW_CONE_OPACITY, ShadowCasters, VisionShadow,
	shadow_triangles,
};
use crate::types::picture_request::PictureKind;
use crate::world::player_cone;

/// Squares beyond the window that still count as casters: their shadows reach into it from the edge.
const CASTER_MARGIN_SQUARES: i32 = 2;

/// The shadow cast from the player's exact position behind the walls and solid squares of his level and outside his cone, as a coverage mask over the
/// world picture. A free camera has no player to cast it, and a scene can switch it off.
pub fn cast_vision_shadow(
	setup: In<Setup>,
	area: In<WindowArea>,
	snapshot: Res<Snapshot>,
	request: Res<RenderRequest>,
	context: Res<RenderContext>,
	mut times: ResMut<PhaseTimes>,
	mut made: Out<VisionShadowMade>,
) {
	let request = request.current();
	let setup = setup.value();
	// pzr:dev D190 the vision polygon is drawn only into a whole picture (the harness path); a held canvas of the window client does not carry it, because the canvas would keep an old shadow while the player moves
	let draws_a_whole_picture = matches!(request.kind, PictureKind::Frame);
	if !draws_a_whole_picture || !setup.has_character || !request.shot.vision_polygon_is_on() {
		return;
	}
	let world = snapshot
		.handle()
		.read()
		.expect("the host does not change the world while a picture is made");
	let render_world = context.world_of(&*world, request);
	let reach = area.value().grown(CASTER_MARGIN_SQUARES);
	let casters = ShadowCasters::read(
		&render_world,
		SquareArea::new(reach.low, reach.high),
		setup.player.level,
	);
	// pzr:dev D191 no full-screen shadow for a sight-blocking tree on the player's square, no skipping of walls at the edge of the loaded area, and the option for the polygon's strength is not read (the default 3 holds)
	let (axis, cosine_threshold) = player_cone(&setup.player);
	let player = (setup.player.x, setup.player.y);
	let triangles = shadow_triangles(
		player,
		&casters,
		Cone {
			axis,
			cosine_threshold,
		},
	);
	let shadow = VisionShadow::draw(
		&triangles,
		&setup.world_camera,
		setup.player.level,
		setup.window,
		f64::from(setup.zoom),
		ALPHA_PER_OPACITY_STEP * DEFAULT_VIEW_CONE_OPACITY,
	);
	made.0 = Some(shadow.shared());
	times.0.lap("vision shadow");
}
