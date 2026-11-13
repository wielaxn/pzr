//! The generated schedules of `tests/support/synthetic.rs` as bevy schedules: the same systems in the same stages, each declaring the same
//! reads and writes, the same ordering sets and the same handoffs, and doing the same work.
//!
//! A generated system declares access to numbered components and channels. Here each number is a component id (`component_ids`) and the
//! system's one parameter is a query that reads and writes exactly those ids, so bevy's conflict check sees the same access as ours. A
//! handoff is an ordering: the producer is a member of a set of its own and the consumer runs after that set. There are no plugins in
//! `bevy_ecs`: the systems of a stage are added to its schedule one after the other, plugin by plugin.

use std::collections::BTreeSet;

use bevy_ecs::component::ComponentId;
use bevy_ecs::prelude::{IntoScheduleConfigs, Query, SystemSet, World};
use bevy_ecs::query::QueryBuilder;
use bevy_ecs::schedule::ScheduleConfigs;
use bevy_ecs::system::{
	BoxedSystem, IntoSystem, QueryParamBuilder, ScheduleSystem, SystemParamBuilder,
};
use bevy_ecs::world::FilteredEntityMut;

use crate::component_ids::{ID_COUNT, register_ids};
use crate::schedule_set::{Bevy, BevyApp};
use crate::synthetic::{Body, SynthSchedule, SynthSystem, spin};

/// The set of the systems of one rank (ordering sets of a stage).
#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
struct RankSet(u32);

/// The set of the one system that produces a handoff.
#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
struct HandoffSet(u32);

/// The component ids a system reads and writes: components first, then channels after them, as in the generated cells.
fn access_ids(
	ids: &[ComponentId],
	components: u32,
	s: &SynthSystem,
) -> (Vec<ComponentId>, Vec<ComponentId>) {
	let channel = |c: &u32| ids[(components + c) as usize];
	let writes: BTreeSet<ComponentId> = s
		.component_writes
		.iter()
		.map(|&c| ids[c as usize])
		.chain(s.channel_writes.iter().chain(&s.produces).map(channel))
		.collect();
	let reads: BTreeSet<ComponentId> = s
		.component_reads
		.iter()
		.map(|&c| ids[c as usize])
		.chain(s.channel_reads.iter().chain(&s.consumes).map(channel))
		.filter(|id| !writes.contains(id))
		.collect();
	(reads.into_iter().collect(), writes.into_iter().collect())
}

/// A system whose access is exactly `reads` and `writes`, and whose body is `body`.
pub fn dynamic_system(
	world: &mut World,
	reads: Vec<ComponentId>,
	writes: Vec<ComponentId>,
	body: Body,
) -> BoxedSystem {
	let iterations = match body {
		Body::Spin(iterations) => iterations,
		Body::Empty => 0,
		Body::Mix => panic!("the comparison runs empty and spinning bodies only"),
	};
	let builder = QueryParamBuilder::new(move |query: &mut QueryBuilder<FilteredEntityMut>| {
		for &id in &reads {
			query.ref_id(id);
		}
		for &id in &writes {
			query.mut_id(id);
		}
	});
	let system =
		(builder,).build_state(world).build_system(move |_entities: Query<FilteredEntityMut>| {
			if iterations > 0 {
				spin(iterations);
			}
		});
	Box::new(IntoSystem::into_system(system))
}

fn configured(
	system: BoxedSystem,
	s: &SynthSystem,
) -> ScheduleConfigs<ScheduleSystem> {
	let mut config = system.into_configs();
	if let Some(rank) = s.set {
		config = config.in_set(RankSet(rank));
	}
	for &rank in &s.before {
		config = config.before(RankSet(rank));
	}
	for &rank in &s.after {
		config = config.after(RankSet(rank));
	}
	for &channel in &s.produces {
		config = config.in_set(HandoffSet(channel));
	}
	for &channel in &s.consumes {
		config = config.after(HandoffSet(channel));
	}
	config
}

/// A bevy app made from a generated schedule, and the component ids its systems declare access to.
pub struct GeneratedApp {
	pub app: BevyApp,
	ids: Vec<ComponentId>,
}

/// An app of `schedule`'s stages with no systems yet.
pub fn empty_generated_app(
	schedule: &SynthSchedule,
	executor: Bevy,
) -> GeneratedApp {
	let mut world = World::new();
	let ids = register_ids(&mut world);
	assert!(
		(schedule.config.components + schedule.channels) as usize <= ID_COUNT,
		"the generated schedule needs more component ids than the tree makes"
	);
	GeneratedApp {
		app: BevyApp::new(world, schedule.config.stages, executor),
		ids,
	}
}

impl GeneratedApp {
	/// Adds the systems of one plugin to every stage's schedule (the schedules are rebuilt at the next run).
	pub fn add_plugin(
		&mut self,
		schedule: &SynthSchedule,
		plugin: usize,
		body: Body,
	) {
		for (stage, plugins) in schedule.systems.iter().enumerate() {
			for s in &plugins[plugin] {
				let (reads, writes) = access_ids(&self.ids, schedule.config.components, s);
				let system = dynamic_system(&mut self.app.world, reads, writes, body);
				self.app.schedules[stage].add_systems(configured(system, s));
			}
		}
	}
}

/// All the plugins added, not yet initialized.
pub fn generated_app(
	schedule: &SynthSchedule,
	body: Body,
	executor: Bevy,
) -> GeneratedApp {
	let mut generated = empty_generated_app(schedule, executor);
	for plugin in 0..schedule.config.plugins {
		generated.add_plugin(schedule, plugin, body);
	}
	generated
}

/// `generated_app` initialized and run once, ready to tick.
pub fn ready_app(
	schedule: &SynthSchedule,
	body: Body,
	executor: Bevy,
) -> BevyApp {
	let mut generated = generated_app(schedule, body, executor);
	generated.app.initialize();
	generated.app.tick();
	let systems: usize = generated.app.schedules.iter().map(|stage| stage.systems_len()).sum();
	assert_eq!(systems, schedule.config.systems, "every generated system is in a bevy schedule");
	generated.app
}
