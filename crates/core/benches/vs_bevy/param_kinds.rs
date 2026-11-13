//! What one kind of parameter costs: 520 identical systems (13 stages of 40), each with a single parameter of one kind, run on one thread.
//! It splits the cost of the "500 function systems" row into its parts, for both schedulers. Two reference rows run the same query as bare
//! `hecs` code, to tell the cost of the scheduler's query parameter from the cost of the store's query.

use std::hint::black_box;

use bevy_ecs::prelude::{Schedule, World as BevyWorld};
use pz_entities::hecs::{PreparedQuery, World};
use pz_entities::{App, PluginCtx, Runner, StageId};

use crate::compare;
use crate::param_systems::{Comp, CompB, Gauge, Other};
use crate::schedule_set::{Bevy, BevyApp};
use crate::stats::{Summary, group_header, measure, row};

const STAGES: usize = 13;
const SYSTEMS_PER_STAGE: usize = 40;

fn nothing() {}

mod bevy_functions {
	use super::{Comp, CompB, Gauge, Other};
	use bevy_ecs::prelude::{Query, Res, ResMut};
	use std::hint::black_box;

	pub fn read_resource(a: Res<Gauge>) {
		black_box(a.0);
	}

	pub fn write_resource(mut b: ResMut<Other>) {
		b.0 = b.0.wrapping_add(1);
	}

	pub fn read_query(q: Query<&Comp>) {
		black_box(q.iter().count());
	}

	pub fn write_query(mut q: Query<&mut CompB>) {
		black_box(q.iter_mut().count());
	}
}

mod our_functions {
	use super::{Comp, CompB, Gauge, Other};
	use pz_entities::{Query, Res, ResMut};
	use std::hint::black_box;

	pub fn read_resource(a: Res<Gauge>) {
		black_box(a.0);
	}

	pub fn write_resource(mut b: ResMut<Other>) {
		b.0 = b.0.wrapping_add(1);
	}

	pub fn read_query(mut q: Query<&Comp>) {
		black_box(q.iter().count());
	}

	pub fn write_query(mut q: Query<&mut CompB>) {
		black_box(q.iter().count());
	}
}

/// One kind of parameter: how each scheduler adds one system of it to a stage.
struct Kind {
	label: &'static str,
	ours: fn(&mut PluginCtx<'_>, StageId, &str),
	bevy: fn(&mut Schedule),
}

macro_rules! kind {
	($label:expr, $our_fn:expr, $bevy_fn:expr) => {
		Kind {
			label: $label,
			ours: |ctx, stage, name| {
				ctx.add_system(stage, $our_fn).named(name);
			},
			bevy: |schedule| {
				schedule.add_systems($bevy_fn);
			},
		}
	};
}

fn kinds() -> [Kind; 5] {
	[
		kind!("no parameter", nothing, nothing),
		kind!("Res<T>", our_functions::read_resource, bevy_functions::read_resource),
		kind!("ResMut<T>", our_functions::write_resource, bevy_functions::write_resource),
		kind!("Query<&C> and a count", our_functions::read_query, bevy_functions::read_query),
		kind!("Query<&mut C> and a count", our_functions::write_query, bevy_functions::write_query),
	]
}

struct KindPlugin {
	add: fn(&mut PluginCtx<'_>, StageId, &str),
}

impl pz_entities::Plugin for KindPlugin {
	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		for stage in 0..STAGES {
			for k in 0..SYSTEMS_PER_STAGE {
				(self.add)(ctx, StageId(stage), &format!("s{stage}.{k}"));
			}
		}
	}
}

fn our_runner(kind: &Kind) -> Runner {
	let stages: Vec<StageId> = (0..STAGES).map(StageId).collect();
	let mut app = App::new(&stages);
	app.resources.insert(Gauge(3));
	app.resources.insert(Other(0));
	app.world.spawn((Comp(1), CompB(2)));
	app.add_plugin(KindPlugin {
		add: kind.ours,
	});
	app.finish().expect("the plan is valid")
}

fn bevy_app(kind: &Kind) -> BevyApp {
	let mut world = BevyWorld::new();
	world.insert_resource(Gauge(3));
	world.insert_resource(Other(0));
	world.spawn((Comp(1), CompB(2)));
	let mut app = BevyApp::new(world, STAGES, Bevy::SingleThreaded);
	for schedule in &mut app.schedules {
		for _ in 0..SYSTEMS_PER_STAGE {
			(kind.bevy)(schedule);
		}
	}
	app.initialize();
	app.tick();
	app
}

/// The same count of queries as bare `hecs` code: a fresh query borrow each time, and a prepared (cached) query.
fn bare_hecs_rows() -> (Summary, Summary) {
	let mut world = World::new();
	world.spawn((Comp(1), CompB(2)));
	let queries = STAGES * SYSTEMS_PER_STAGE;
	let fresh = measure(
		|| {
			for _ in 0..queries {
				black_box(world.query::<&Comp>().iter().count());
			}
		},
		None,
	);
	let mut prepared = PreparedQuery::<&Comp>::default();
	let cached = measure(
		|| {
			for _ in 0..queries {
				black_box(prepared.query(&world).iter().count());
			}
		},
		None,
	);
	(fresh, cached)
}

pub fn run() {
	compare::header(&format!(
		"One kind of parameter, {} identical systems ({STAGES} stages of {SYSTEMS_PER_STAGE}), one thread",
		STAGES * SYSTEMS_PER_STAGE
	));
	for kind in kinds() {
		let mut ours = our_runner(&kind);
		let mut bevy = bevy_app(&kind);
		compare::row(kind.label, &measure(|| ours.tick(), None), &measure(|| bevy.tick(), None));
	}
	let (fresh, cached) = bare_hecs_rows();
	group_header(&format!(
		"Bare `hecs` for reference (no scheduler): the same {} queries of `&C` with a count",
		STAGES * SYSTEMS_PER_STAGE
	));
	row("fresh query borrow each time (`world.query::<&C>()`)", &fresh);
	row("prepared query (`PreparedQuery`, matches cached)", &cached);
}
