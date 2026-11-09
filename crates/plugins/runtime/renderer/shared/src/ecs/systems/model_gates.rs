//! Plan: gives the gates and fence doors the stock draws from a 3D model the picture of that model.

use pz_entities::{In, Out, Res, ResMut};

use crate::ecs::handoffs::{GatesModelled, SquaresLoaded};
use crate::ecs::resources::context::RenderContext;
use crate::ecs::resources::phase_times::PhaseTimes;
use crate::ecs::resources::request::RenderRequest;
use crate::ecs::resources::snapshot::Snapshot;
use crate::frame::model_gates as model;
use crate::sprites::SpriteLibrary;

/// When the rules ask for it, a gate drawn whole takes the picture of its model in place of its flat sprite.
pub fn model_gates(
	loaded: In<SquaresLoaded>,
	snapshot: Res<Snapshot>,
	request: Res<RenderRequest>,
	context: Res<RenderContext>,
	mut library: ResMut<SpriteLibrary>,
	mut times: ResMut<PhaseTimes>,
	modelled: Out<GatesModelled>,
) {
	let mut raws = loaded.take();
	if context.rules.gates_from_model {
		let world = snapshot
			.handle()
			.read()
			.expect("the host does not change the world while a picture is made");
		let render_world = context.world_of(&*world, request.current());
		model(&mut raws, &mut library, render_world.gate_models());
	}
	times.0.lap("model gates");
	modelled.put(raws);
}
