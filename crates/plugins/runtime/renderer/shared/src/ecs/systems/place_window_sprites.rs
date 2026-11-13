//! Plan: where each sprite of the squares lands in the picture.

use pz_entities::{In, Out, Res, ResMut};

use crate::ecs::handoffs::{
	PictureLights, PlacedSprites, Setup, SquareFacts, SquareLists, TileSprites,
};
use crate::ecs::resources::context::RenderContext;
use crate::ecs::resources::phase_times::PhaseTimes;
use crate::ecs::resources::tree_fades::TreeFades;
use crate::frame::place_sprites;
use crate::world::trees::env::{TreeEnv, TreeOptions, room_facts};
use crate::world::trees::fade::{Character, RoomFacts};

/// The units a window's middle lies above the player's feet (projection C1).
const FEET_BELOW_MIDDLE: f32 = 56.0;

/// Places the sprites of the squares in square order: their rectangles, light, fade and pass.
// The scheduler takes a system's inputs as parameters (up to eight), so the count follows what the one job reads.
#[allow(clippy::too_many_arguments)]
pub fn place_window_sprites(
	squares: In<SquareLists>,
	setup: In<Setup>,
	facts: In<SquareFacts>,
	lights: In<PictureLights>,
	context: Res<RenderContext>,
	mut fades: ResMut<TreeFades>,
	mut times: ResMut<PhaseTimes>,
	placed: Out<TileSprites>,
) {
	let setup = setup.value();
	let view = &setup.viewpoint;
	let character = setup.has_character.then_some(Character {
		x: view.x,
		y: view.y,
		level: view.level,
		// TF3 a: the host says whether the player aims
		aiming: fades.aiming,
		in_vehicle: fades.in_vehicle,
	});
	let rooms = character.as_ref().map_or(RoomFacts::NONE, |c| room_facts(c, facts.value()));
	// The see-through zone is centred on the window's middle (tree-fade.md TF5), not on the player: an aim pan moves them apart.
	let (looks_x, looks_y) = setup.view_centre.unwrap_or((view.x, view.y));
	let feet = setup.world_camera.exact_position(looks_x, looks_y, f64::from(view.level));
	let zone_centre = (feet.0 as f32, feet.1 as f32 - FEET_BELOW_MIDDLE);
	// The trees left undrawn outside the window, and so the trees whose fade steps, are those of the window the picture is shown through, not of the
	// canvas drawn around it: the picture of the window must not depend on the rectangle it is drawn in.
	let window_half = (setup.window_units.0 / 2.0, setup.window_units.1 / 2.0);
	let clock = fades.clock.map(|clock| (clock, fades.in_vehicle));
	let mut trees = TreeEnv::new(
		character,
		rooms,
		clock,
		&mut fades.states,
		TreeOptions {
			outline_on_branches: context.rules.tree_branches_get_outlines,
			crown_cut: context.rules.tall_trees_lose_their_crown,
			dissolve: context.rules.tree_fade_dissolves,
			cull_by_foot: context.rules.trees_are_culled_by_their_foot,
			new_trees_fade_in: context.rules.new_trees_fade_in,
			fade_seconds: context.rules.tree_fade_is_quick.then(|| {
				(
					context.rules.tree_fade_out_millis as f32 / 1000.0,
					context.rules.tree_fade_in_millis as f32 / 1000.0,
				)
			}),
			zone_centre,
			window_half,
		},
	);
	let mut tiles = PlacedSprites::default();
	tiles.sprites = place_sprites(
		&squares.0,
		&setup.world_camera,
		view,
		lights.value(),
		&context.rules,
		&mut trees,
		&mut tiles.missing,
	);
	placed.put(tiles);
	times.0.lap("place sprites");
}
