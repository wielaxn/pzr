//! Plan: the sprites of every square that is made for this picture, before their images are found.

use pz_entities::{In, Out, Res};

use crate::ecs::handoffs::{Cutaway, RawSquares, SquareEntries};
use crate::ecs::resources::context::RenderContext;
use crate::ecs::resources::request::RenderRequest;
use crate::ecs::resources::snapshot::Snapshot;
use crate::frame::{Highlights, raw_square_lists as raw_lists};

/// The sprites of each square the cut-away plan touches (or all, when nothing is kept), in drawing order, by name.
pub fn raw_square_lists(
	entries: In<SquareEntries>,
	cutaway: In<Cutaway>,
	snapshot: Res<Snapshot>,
	request: Res<RenderRequest>,
	context: Res<RenderContext>,
	raws: Out<RawSquares>,
) {
	let request = request.current();
	let world = snapshot
		.handle()
		.read()
		.expect("the host does not change the world while a picture is made");
	let render_world = context.world_of(&*world, request);
	let highlights = Highlights::of(&request.object_highlights, request.shot.settings.player_position());
	raws.put(entries.with(|entries| {
		raw_lists(entries, &request.shot, &render_world, cutaway.value(), &highlights)
	}));
}
