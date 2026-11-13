//! A schedule of independent systems: a given number of stages with a given number of systems each, every system writing a component of its
//! own, so nothing conflicts and every system could run beside every other. The work of a system is a spin of known length.

use pz_entities::{
	Access, App, ClosureSystem, Plugin, PluginCtx, PluginKey, Runner, StageId, SystemIo,
};

use crate::synthetic::spin;

/// Systems are spread over at most this many plugins.
const MAX_PLUGINS: usize = 4;

#[derive(Clone, Copy)]
pub struct Uniform {
	pub stages: usize,
	pub per_stage: usize,
	pub iterations: u64,
}

struct UniformPlugin {
	index: usize,
	plugins: usize,
	shape: Uniform,
}

impl Plugin for UniformPlugin {
	fn key(&self) -> PluginKey {
		PluginKey::numbered::<Self>(self.index as u32)
	}

	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		for stage in 0..self.shape.stages {
			for k in (self.index..self.shape.per_stage).step_by(self.plugins) {
				let mut access = Access::default();
				access.write_component(k as u32);
				let iterations = self.shape.iterations;
				ctx.add_boxed(
					StageId(stage),
					Box::new(ClosureSystem {
						name: format!("u{stage}.{k}"),
						access,
						io: SystemIo::default(),
						body: Box::new(move |_| spin(iterations)),
					}),
				);
			}
		}
	}
}

impl Uniform {
	pub fn app(self) -> App {
		let stages: Vec<StageId> = (0..self.stages).map(StageId).collect();
		let mut app = App::new(&stages);
		let plugins = self.per_stage.clamp(1, MAX_PLUGINS);
		for index in 0..plugins {
			app.add_plugin(UniformPlugin {
				index,
				plugins,
				shape: self,
			});
		}
		app
	}

	pub fn runner(self) -> Runner {
		self.app().finish().expect("the plan is valid")
	}
}
