//! Plan: repaints the plain closed west doors of the made lists from their skin.

use pz_entities::{In, Out, Res, ResMut};

use crate::ecs::handoffs::{DoorsRepainted, GatesModelled};
use crate::ecs::resources::context::RenderContext;
use crate::ecs::resources::phase_times::PhaseTimes;
use crate::ecs::resources::request::RenderRequest;
use crate::ecs::resources::snapshot::Snapshot;
use crate::frame::repaint_west_doors as repaint;
use crate::sprites::SpriteLibrary;

/// When the rules ask for it, a plain closed west door takes the colours of its group's north picture turned left to right.
pub fn repaint_west_doors(
	loaded: In<GatesModelled>,
	snapshot: Res<Snapshot>,
	request: Res<RenderRequest>,
	context: Res<RenderContext>,
	mut library: ResMut<SpriteLibrary>,
	mut times: ResMut<PhaseTimes>,
	repainted: Out<DoorsRepainted>,
) {
	let mut raws = loaded.take();
	if context.rules.west_doors_from_skin {
		let world = snapshot
			.handle()
			.read()
			.expect("the host does not change the world while a picture is made");
		let render_world = context.world_of(&*world, request.current());
		repaint(&mut raws, &mut library, render_world.door_skins());
	}
	times.0.lap("repaint west doors");
	repainted.put(raws);
}
