//! Plan: the squares of each level the picture draws.

use pz_entities::{In, Out, Res};

use crate::ecs::handoffs::{Cutaway, Setup, VisibleTiles};
use crate::ecs::resources::context::RenderContext;
use crate::ecs::resources::request::RenderRequest;
use crate::ecs::resources::snapshot::Snapshot;
use crate::frame::visible_tiles;

/// The squares in the window that the level plan and the collapsed buildings do not hide, level by level.
pub fn find_visible_squares(
	setup: In<Setup>,
	cutaway: In<Cutaway>,
	snapshot: Res<Snapshot>,
	request: Res<RenderRequest>,
	context: Res<RenderContext>,
	mut visible: Out<VisibleTiles>,
) {
	let request = request.current();
	let world = snapshot
		.handle()
		.read()
		.expect("the host does not change the world while a picture is made");
	let render_world = context.world_of(&*world, request);
	visible.0 =
		visible_tiles(&request.shot, &setup.value().world_camera, &render_world, cutaway.value());
}
