//! Plan: keeps the finished plain lists of the chunk levels that were missing.

use pz_entities::{In, Out, Res};

use crate::ecs::handoffs::{KeptGrids, MissingChunks, MissingFinished, VisibleTiles};
use crate::ecs::resources::context::RenderContext;
use crate::ecs::resources::request::RenderRequest;
use crate::ecs::resources::snapshot::Snapshot;
use crate::frame::keep_missing_lists as keep;

/// Puts each finished chunk level in the world's kept lists and in the grid of its level, and gives the grid of every level.
pub fn keep_missing_lists(
	chunks: In<MissingChunks>,
	finished: In<MissingFinished>,
	visible: In<VisibleTiles>,
	snapshot: Res<Snapshot>,
	request: Res<RenderRequest>,
	context: Res<RenderContext>,
	mut grids: Out<KeptGrids>,
) {
	if !chunks.is_made() {
		return;
	}
	let world = snapshot
		.handle()
		.read()
		.expect("the host does not change the world while a picture is made");
	let render_world = context.world_of(&*world, request.current());
	grids.0 = Some(keep(chunks.take(), finished.take(), &visible.0, &render_world, &context.rules));
}
