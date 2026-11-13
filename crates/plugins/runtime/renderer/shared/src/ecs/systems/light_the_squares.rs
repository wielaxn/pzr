//! Plan: the light of every square the picture draws (`spec/render/lighting-grid.md` LG10, `vision-darkening.md`).

use std::sync::Arc;
use std::time::Instant;

use pz_entities::{In, Out, Res, ResMut};
use pz_light::LightArea;
use pz_world::Level;

use crate::ecs::handoffs::{PictureLights, SkyLight, VisibleTiles};
use crate::ecs::resources::context::RenderContext;
use crate::ecs::resources::phase_times::PhaseTimes;
use crate::ecs::resources::player_light::PlayerLight;
use crate::ecs::resources::request::RenderRequest;
use crate::ecs::resources::snapshot::Snapshot;
use crate::lighting::{KeptLights, LightInputs, SquareLights, SwitchRules, with_pan_margin};

/// The squares of each level the picture draws, as the rectangles the light is made for.
fn drawn_areas(visible: &VisibleTiles) -> Vec<(Level, LightArea)> {
	visible
		.0
		.iter()
		.filter_map(|tiles| {
			let (low, high) = tiles.bounds()?;
			Some((tiles.level(), LightArea::new(low, high)))
		})
		.collect()
}

/// The colour of each square, and of the corners of the floors and walls, on every level the picture draws. With the lighting switched off every
/// sprite is drawn at full strength. A client's picture reads the grids of the last renewal while it is younger than the stock's `lightFPS`
/// allows and they still reach it (LG10); a picture of a fresh world makes its own.
// The scheduler takes a system's inputs as parameters, so the count follows what the one job reads.
#[allow(clippy::too_many_arguments)]
pub fn light_the_squares(
	visible: In<VisibleTiles>,
	sky: In<SkyLight>,
	snapshot: Res<Snapshot>,
	request: Res<RenderRequest>,
	context: Res<RenderContext>,
	mut light: ResMut<PlayerLight>,
	mut times: ResMut<PhaseTimes>,
	mut lights: Out<PictureLights>,
) {
	let request = request.current();
	let shadowed_level = request.shot.vision_polygon_is_on().then_some(request.shot.settings.z);
	if request.shot.lighting_is_off() {
		// pzr:dev D189 a picture with the lighting switched off draws every square at full strength, the unseen ones too, where the stock's keep their vertex colours (its pictures of such scenes black out squares its seen flags do not say)
		lights.0 = Some(Arc::new(
			SquareLights::everything_lit(light.seen.clone()).with_vision_shadow_on(shadowed_level),
		));
		times.0.lap("light squares");
		return;
	}
	let world = snapshot
		.handle()
		.read()
		.expect("the host does not change the world while a picture is made");
	let render_world = context.world_of(&*world, request);
	let drawn = drawn_areas(&visible);
	let inputs = LightInputs {
		sky: *sky.value(),
		nudges_walls: context.rules.walls_nudge_their_corners,
		seen_version: light.seen.version(),
		world_revision: world.revision().0,
	};
	let keeps_grids = request.seen_before.is_remembered();
	let now = Instant::now();
	if keeps_grids
		&& let Some(kept) = &light.kept
		&& kept.serves(&inputs, &drawn, now, light.rate)
	{
		lights.0 = Some(kept.lights.clone());
		times.0.lap("light squares");
		return;
	}
	let areas = if keeps_grids {
		with_pan_margin(&drawn)
	} else {
		drawn
	};
	let made = Arc::new(
		SquareLights::of_picture(
			&render_world,
			&areas,
			inputs.sky,
			light.seen.clone(),
			inputs.nudges_walls,
			SwitchRules {
				listed: &request.shot.switch_states,
				unlisted_rooms_are_dark: request.shot.rooms_start_dark,
			},
			&request.shot.stock_vertices,
		)
		.with_vision_shadow_on(shadowed_level),
	);
	if keeps_grids {
		light.kept = Some(KeptLights {
			lights: made.clone(),
			inputs,
			areas,
			made_at: now,
		});
	}
	lights.0 = Some(made);
	times.0.lap("light squares");
}
