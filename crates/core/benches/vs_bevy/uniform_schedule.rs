//! The schedule of `scheduler/uniform.rs` for bevy: stages of independent systems, each writing a component of its own, with a spin of
//! known length as the work.

use bevy_ecs::prelude::{IntoScheduleConfigs, World};

use crate::component_ids::register_ids;
use crate::generated_schedule::dynamic_system;
use crate::schedule_set::{Bevy, BevyApp};
use crate::synthetic::Body;
use crate::uniform::Uniform;

/// Not yet initialized.
pub fn uniform_app(
	shape: Uniform,
	executor: Bevy,
) -> BevyApp {
	let mut world = World::new();
	let ids = register_ids(&mut world);
	let mut app = BevyApp::new(world, shape.stages, executor);
	for stage in 0..shape.stages {
		for &id in &ids[..shape.per_stage] {
			let system =
				dynamic_system(&mut app.world, Vec::new(), vec![id], Body::Spin(shape.iterations));
			app.schedules[stage].add_systems(system.into_configs());
		}
	}
	app
}

/// Initialized and run once.
pub fn ready_uniform_app(
	shape: Uniform,
	executor: Bevy,
) -> BevyApp {
	let mut app = uniform_app(shape, executor);
	app.initialize();
	app.tick();
	app
}
