//! Plan: the kept plain lists of the squares of the window, and the chunk levels that are not kept yet.

use pz_entities::{In, Out, Res};

use crate::ecs::handoffs::{VisibleTiles, WantedLists};
use crate::ecs::resources::context::RenderContext;
use crate::ecs::resources::request::RenderRequest;
use crate::ecs::resources::snapshot::Snapshot;
use crate::frame::find_kept_lists as find;

/// Finds the kept plain list of every square of the window. A world that keeps nothing, or a scene that adds tiles of its own, wants none.
pub fn find_kept_lists(
	visible: In<VisibleTiles>,
	snapshot: Res<Snapshot>,
	request: Res<RenderRequest>,
	context: Res<RenderContext>,
	wanted: Out<WantedLists>,
) {
	let request = request.current();
	let world = snapshot
		.handle()
		.read()
		.expect("the host does not change the world while a picture is made");
	let render_world = context.world_of(&*world, request);
	if let Some(found) = find(&request.shot, &visible.0, &render_world, &context.rules) {
		wanted.put(found);
	}
}
