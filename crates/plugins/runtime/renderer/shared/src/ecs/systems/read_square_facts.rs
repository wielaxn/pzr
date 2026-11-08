//! Extract: what the cut-away rules need to know of each square in reach, read from the snapshot of the world.

use std::sync::Arc;

use pz_entities::{In, Out, Res};

use crate::ecs::handoffs::{Setup, SquareFacts, WindowArea};
use crate::ecs::resources::context::RenderContext;
use crate::ecs::resources::request::RenderRequest;
use crate::ecs::resources::snapshot::Snapshot;
use crate::world::build_square_map;

/// Reads the facts of the squares in the window's area (and a margin round it) as the player sees them.
pub fn read_square_facts(
	setup: In<Setup>,
	area: In<WindowArea>,
	snapshot: Res<Snapshot>,
	request: Res<RenderRequest>,
	context: Res<RenderContext>,
	mut facts: Out<SquareFacts>,
) {
	let request = request.current();
	let world = snapshot
		.handle()
		.read()
		.expect("the host does not change the world while a picture is made");
	let render_world = context.world_of(&*world, request);
	let map =
		build_square_map(&render_world, *area.value(), &setup.value().player, &*request.sight);
	facts.0 = Some(Arc::new(map));
}
