//! Plan: gives the gates of the plain lists that were not kept the picture of their model.

use pz_entities::{In, Out, Res, ResMut};

use crate::ecs::handoffs::{MissingGatesModelled, MissingLoaded};
use crate::ecs::resources::context::RenderContext;
use crate::ecs::resources::phase_times::PhaseTimes;
use crate::ecs::resources::request::RenderRequest;
use crate::ecs::resources::snapshot::Snapshot;
use crate::frame::model_gates as model;
use crate::sprites::SpriteLibrary;

/// The same rule as for the made lists.
pub fn model_missing_gates(
	loaded: In<MissingLoaded>,
	snapshot: Res<Snapshot>,
	request: Res<RenderRequest>,
	context: Res<RenderContext>,
	mut library: ResMut<SpriteLibrary>,
	mut times: ResMut<PhaseTimes>,
	modelled: Out<MissingGatesModelled>,
) {
	if !loaded.is_made() {
		return;
	}
	let mut raws = loaded.take();
	if context.rules.gates_from_model {
		let world = snapshot
			.handle()
			.read()
			.expect("the host does not change the world while a picture is made");
		let render_world = context.world_of(&*world, request.current());
		model(&mut raws, &mut library, render_world.gate_models());
	}
	times.0.lap("model missing gates");
	modelled.put(raws);
}
