//! Plan: repaints the plain closed west doors of the plain lists that were not kept.

use pz_entities::{In, Out, Res, ResMut};

use crate::ecs::handoffs::{MissingDoorsRepainted, MissingGatesModelled};
use crate::ecs::resources::context::RenderContext;
use crate::ecs::resources::phase_times::PhaseTimes;
use crate::ecs::resources::request::RenderRequest;
use crate::ecs::resources::snapshot::Snapshot;
use crate::frame::repaint_west_doors as repaint;
use crate::sprites::SpriteLibrary;

/// The same rule as for the made lists; a kept plain list has no cut walls, so none are cut here.
pub fn repaint_missing_west_doors(
	loaded: In<MissingGatesModelled>,
	snapshot: Res<Snapshot>,
	request: Res<RenderRequest>,
	context: Res<RenderContext>,
	mut library: ResMut<SpriteLibrary>,
	mut times: ResMut<PhaseTimes>,
	repainted: Out<MissingDoorsRepainted>,
) {
	if !loaded.is_made() {
		return;
	}
	let mut raws = loaded.take();
	if context.rules.west_doors_from_skin {
		let world = snapshot
			.handle()
			.read()
			.expect("the host does not change the world while a picture is made");
		let render_world = context.world_of(&*world, request.current());
		repaint(&mut raws, &mut library, render_world.door_skins());
	}
	times.0.lap("repaint missing west doors");
	repainted.put(raws);
}
