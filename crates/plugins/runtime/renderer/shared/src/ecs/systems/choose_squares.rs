//! Plan: what each square of the picture is made of.

use pz_entities::{In, Out, Res, ResMut};

use crate::ecs::handoffs::{Cutaway, KeptGrids, SquareEntries, VisibleTiles};
use crate::ecs::resources::context::RenderContext;
use crate::ecs::resources::phase_times::PhaseTimes;
use crate::ecs::resources::request::RenderRequest;
use crate::ecs::resources::snapshot::Snapshot;
use crate::floor_items::scene_items;
use crate::frame::{Highlights, choose_square_entries};

/// For each visible square in drawing order: its kept plain list, or the contents its list is made from because a cut-away rule touches it
/// or nothing is kept. The scene's own tiles and the floor items are added.
// The scheduler takes a system's inputs as parameters (up to eight), so the count follows what the one job reads.
#[allow(clippy::too_many_arguments)]
pub fn choose_squares(
	visible: In<VisibleTiles>,
	grids: In<KeptGrids>,
	cutaway: In<Cutaway>,
	snapshot: Res<Snapshot>,
	request: Res<RenderRequest>,
	context: Res<RenderContext>,
	mut times: ResMut<PhaseTimes>,
	entries: Out<SquareEntries>,
) {
	let request = request.current();
	let world = snapshot
		.handle()
		.read()
		.expect("the host does not change the world while a picture is made");
	let render_world = context.world_of(&*world, request);
	let mut floor_items = scene_items(&request.shot);
	floor_items.extend(request.floor_items.iter().cloned());
	entries.put(choose_square_entries(
		&request.shot,
		&floor_items,
		&request.object_swings,
		&Highlights::of(&request.object_highlights, request.shot.settings.player_position()),
		&visible.0,
		grids.0.as_deref(),
		&render_world,
		cutaway.value(),
		&mut times.0,
	));
}
