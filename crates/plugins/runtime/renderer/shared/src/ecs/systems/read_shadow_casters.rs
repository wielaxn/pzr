//! Plan: what blocks the character's sight around the picture, for the vision polygon (`spec/render/vision-darkening.md` VD7).

use std::sync::Arc;

use pz_entities::{In, Res, ResMut};
use pz_world::SquareArea;

use crate::ecs::handoffs::{Setup, WindowArea};
use crate::ecs::resources::context::RenderContext;
use crate::ecs::resources::phase_times::PhaseTimes;
use crate::ecs::resources::player_light::PlayerLight;
use crate::ecs::resources::read_casters::ReadCasters;
use crate::ecs::resources::request::RenderRequest;
use crate::ecs::resources::snapshot::Snapshot;
use crate::lighting::vision_shadow::ShadowCasters;
use crate::types::vision_casters::VisionCasters;

/// Squares beyond the window that still count as casters: the host moves the window over a held canvas, and the shadows cast from the squares just
/// beyond its edge reach into it from there.
pub const CASTER_MARGIN_SQUARES: i32 = 8;

/// Reads the sight-blocking edges and squares of the character's level over the window and its margin. A free camera has no character to cast a
/// polygon from, and a scene can switch the polygon off: then nothing is read.
// The scheduler takes a system's inputs as parameters, so the count follows what the one job reads.
#[allow(clippy::too_many_arguments)]
pub fn read_shadow_casters(
	setup: In<Setup>,
	area: In<WindowArea>,
	snapshot: Res<Snapshot>,
	request: Res<RenderRequest>,
	context: Res<RenderContext>,
	light: Res<PlayerLight>,
	mut times: ResMut<PhaseTimes>,
	mut read: ResMut<ReadCasters>,
) {
	let request = request.current();
	let setup = setup.value();
	if !setup.has_character || !request.shot.vision_polygon_is_on() {
		read.0 = None;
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
	read.0 = Some(Arc::new(VisionCasters {
		level: setup.player.level,
		casters,
		view_cone_opacity: light.view_cone_opacity,
	}));
	times.0.lap("vision casters");
}
