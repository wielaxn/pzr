//! Function systems with parameters, the same functions for both schedulers: 500 systems in 13 stages and 25 plugins' worth of
//! registrations, each reading a resource and a component query, and some writing a resource or a component. Here both sides fetch real
//! parameters for every run (a lock or a borrow, a query state check), which the generated closures of the other tables do not.

use bevy_ecs::prelude::{Component, Resource, World};
use pz_entities::{App, Plugin, PluginCtx, Runner, StageId};

use crate::schedule_set::{Bevy, BevyApp};

pub const STAGES: usize = 13;
pub const PLUGINS: usize = 25;
/// Systems in all: one per (plugin, stage) pair, and a second one in the first `SYSTEMS - PLUGINS * STAGES` pairs.
pub const SYSTEMS: usize = 500;
const KINDS: usize = 6;

#[derive(Resource)]
pub struct Gauge(pub u64);
#[derive(Resource)]
pub struct Other(pub u64);
#[derive(Component)]
pub struct Comp(#[allow(dead_code)] pub u32);
#[derive(Component)]
pub struct CompB(#[allow(dead_code)] pub u32);

/// The six functions as bevy takes them.
mod bevy_functions {
	use super::{Comp, CompB, Gauge, Other};
	use bevy_ecs::prelude::{Query, Res, ResMut};
	use std::hint::black_box;

	macro_rules! param_systems {
		($($name:ident),*) => { $(
			pub fn $name(a: Res<Gauge>, mut b: ResMut<Other>, q: Query<&Comp>) {
				b.0 = b.0.wrapping_add(a.0);
				black_box(q.iter().count());
			}
		)* };
	}
	param_systems!(pa0, pa1, pa2, pa3);

	pub fn pb0(
		a: Res<Gauge>,
		mut q: Query<&mut CompB>,
	) {
		black_box((a.0, q.iter_mut().count()));
	}

	pub fn pb1(
		a: Res<Gauge>,
		q: Query<&Comp>,
	) {
		black_box((a.0, q.iter().count()));
	}
}

/// The same six functions as pz-entities takes them.
mod our_functions {
	use super::{Comp, CompB, Gauge, Other};
	use pz_entities::{Query, Res, ResMut};
	use std::hint::black_box;

	macro_rules! param_systems {
		($($name:ident),*) => { $(
			pub fn $name(a: Res<Gauge>, mut b: ResMut<Other>, mut q: Query<&Comp>) {
				b.0 = b.0.wrapping_add(a.0);
				black_box(q.iter().count());
			}
		)* };
	}
	param_systems!(pa0, pa1, pa2, pa3);

	pub fn pb0(
		a: Res<Gauge>,
		mut q: Query<&mut CompB>,
	) {
		black_box((a.0, q.iter().count()));
	}

	pub fn pb1(
		a: Res<Gauge>,
		mut q: Query<&Comp>,
	) {
		black_box((a.0, q.iter().count()));
	}
}

/// How many systems the pair (plugin, stage) registers.
fn systems_in(
	plugin: usize,
	stage: usize,
) -> usize {
	1 + usize::from(plugin * STAGES + stage < SYSTEMS - PLUGINS * STAGES)
}

pub fn bevy_app(executor: Bevy) -> BevyApp {
	let mut world = World::new();
	world.insert_resource(Gauge(3));
	world.insert_resource(Other(0));
	world.spawn((Comp(1), CompB(2)));
	let mut app = BevyApp::new(world, STAGES, executor);
	for plugin in 0..PLUGINS {
		for (stage, schedule) in app.schedules.iter_mut().enumerate() {
			for k in 0..systems_in(plugin, stage) {
				match (plugin + stage + k) % KINDS {
					0 => schedule.add_systems(bevy_functions::pa0),
					1 => schedule.add_systems(bevy_functions::pa1),
					2 => schedule.add_systems(bevy_functions::pa2),
					3 => schedule.add_systems(bevy_functions::pa3),
					4 => schedule.add_systems(bevy_functions::pb0),
					_ => schedule.add_systems(bevy_functions::pb1),
				};
			}
		}
	}
	app.initialize();
	app.tick();
	app
}

struct ParamPlugin {
	index: usize,
}

impl Plugin for ParamPlugin {
	fn key(&self) -> pz_entities::PluginKey {
		pz_entities::PluginKey::numbered::<Self>(self.index as u32)
	}

	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		for stage in 0..STAGES {
			for k in 0..systems_in(self.index, stage) {
				let name = format!("p{}.s{stage}.{k}", self.index);
				let id = StageId(stage);
				let builder = match (self.index + stage + k) % KINDS {
					0 => ctx.add_system(id, our_functions::pa0),
					1 => ctx.add_system(id, our_functions::pa1),
					2 => ctx.add_system(id, our_functions::pa2),
					3 => ctx.add_system(id, our_functions::pa3),
					4 => ctx.add_system(id, our_functions::pb0),
					_ => ctx.add_system(id, our_functions::pb1),
				};
				builder.named(&name);
			}
		}
	}
}

pub fn our_app() -> App {
	let stages: Vec<StageId> = (0..STAGES).map(StageId).collect();
	let mut app = App::new(&stages);
	app.resources.insert(Gauge(3));
	app.resources.insert(Other(0));
	app.world.spawn((Comp(1), CompB(2)));
	for index in 0..PLUGINS {
		app.add_plugin(ParamPlugin {
			index,
		});
	}
	app
}

pub fn our_runner() -> Runner {
	our_app().finish().expect("the plan is valid")
}
