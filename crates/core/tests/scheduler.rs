//! Partial Rust port of the author's own engine (C++).
//!
//! The scheduler through its public API: ordering by declared access, conflicts, the serial fast path against
//! the planned wave order, deferred commands, plugin ordering and handoff.

use std::marker::PhantomData;
use std::sync::Arc;
use std::time::Duration;

use pz_entities::{
	App, Commands, Executor, In, Local, LocalGraph, Out, PlanError, Plugin, PluginCtx, PluginKey,
	Query, Res, ResMut, Runner, Stage, StageId, Stepping, Time, deps, plan_federated,
};

#[path = "support/chaos.rs"]
mod chaos;
#[path = "support/synthetic.rs"]
mod synthetic;

use synthetic::{Body, SynthConfig, SynthSchedule, build_runner, cells_hash, new_cells};

#[derive(Default)]
struct Log(Vec<&'static str>);

struct Count(usize);

struct Alpha(#[allow(dead_code)] u32);

struct Beta(#[allow(dead_code)] u32);

/// The stages the tests use.
#[derive(Clone, Copy, Debug)]
enum TestStage {
	Update,
	Other,
	Spawn,
	After,
	Early,
	Late,
	A,
	B,
	Nowhere,
}

impl Stage for TestStage {
	fn index(self) -> usize {
		self as usize
	}
}

const STAGE: TestStage = TestStage::Update;

/// The ordering set of the set tests.
struct Last;

/// Marker types: each names one test plugin, since a plugin is its type.
struct P;
struct Base;
struct NeedsBase;
struct Provider;
struct User;
/// A plugin that exists but is never added.
struct Gone;

impl Plugin for Gone {
	fn build(
		&self,
		_: &mut PluginCtx<'_>,
	) {
	}
}

struct Left;
struct Right;

/// A plugin that registers the given systems into one stage, for tests of ordering. `K` tells the plugins apart.
struct Setup<K> {
	dependencies: Vec<PluginKey>,
	build: Box<dyn Fn(&mut PluginCtx<'_>)>,
	kind: PhantomData<fn() -> K>,
}

impl<K: 'static> Plugin for Setup<K> {
	fn dependencies(&self) -> Vec<PluginKey> {
		self.dependencies.clone()
	}

	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		(self.build)(ctx);
	}
}

fn plugin<K: 'static>(build: impl Fn(&mut PluginCtx<'_>) + 'static) -> Setup<K> {
	Setup {
		dependencies: Vec::new(),
		build: Box::new(build),
		kind: PhantomData,
	}
}

impl<K> Setup<K> {
	fn depending_on(
		mut self,
		dependencies: Vec<PluginKey>,
	) -> Self {
		self.dependencies = dependencies;
		self
	}
}

/// A system's name without the plugin in front of it.
fn bare(name: &str) -> &str {
	name.rsplit("::").next().expect("a name")
}

fn app_with_log() -> App {
	let mut app = App::new(&[STAGE]);
	app.resources.insert(Log::default());
	app
}

fn first(mut log: ResMut<Log>) {
	log.0.push("first");
}

fn second(mut log: ResMut<Log>) {
	log.0.push("second");
}

fn third(mut log: ResMut<Log>) {
	log.0.push("third");
}

fn fourth(mut log: ResMut<Log>) {
	log.0.push("fourth");
}

fn fifth(mut log: ResMut<Log>) {
	log.0.push("fifth");
}

fn log_of(runner: &Runner) -> Vec<&'static str> {
	runner.resources.read::<Log>().expect("log").0.clone()
}

fn writes_alpha(_q: Query<&mut Alpha>) {}

fn reads_alpha(_q: Query<&Alpha>) {}

fn reads_alpha_again(_q: Query<&Alpha>) {}

fn writes_beta(_q: Query<&mut Beta>) {}

fn reads_alpha_writes_beta(
	_a: Query<&Alpha>,
	_b: Query<&mut Beta>,
) {
}

fn plan_edges(runner: &Runner) -> Vec<(&str, &str)> {
	let plan = runner.plan(STAGE).expect("stage");
	plan.edges
		.iter()
		.map(|&(a, b)| {
			(
				bare(runner.system_name(STAGE, a).expect("a")),
				bare(runner.system_name(STAGE, b).expect("b")),
			)
		})
		.collect()
}

#[test]
fn access_comes_from_the_parameter_types() {
	let mut app = App::new(&[STAGE]);
	app.add_plugin(plugin::<P>(|ctx| {
		ctx.add_system(STAGE, writes_alpha);
		ctx.add_system(STAGE, reads_alpha);
		ctx.add_system(STAGE, reads_alpha_again);
		ctx.add_system(STAGE, writes_beta);
		ctx.add_system(STAGE, reads_alpha_writes_beta);
	}));
	let runner = app.finish().expect("plan");
	let edges = plan_edges(&runner);
	// write against read and write against write conflict; read against read and different types do not
	assert!(edges.contains(&("writes_alpha", "reads_alpha")));
	assert!(edges.contains(&("writes_alpha", "reads_alpha_again")));
	assert!(edges.contains(&("writes_alpha", "reads_alpha_writes_beta")));
	assert!(edges.contains(&("writes_beta", "reads_alpha_writes_beta")));
	assert!(!edges.iter().any(|&(a, b)| a == "reads_alpha" && b == "reads_alpha_again"));
	assert!(!edges.iter().any(|&(a, b)| a == "writes_beta" && b == "reads_alpha"));
	assert_eq!(edges.len(), 4);
}

#[test]
fn systems_that_do_not_conflict_share_a_wave() {
	let mut app = App::new(&[STAGE]);
	app.add_plugin(plugin::<P>(|ctx| {
		ctx.add_system(STAGE, reads_alpha);
		ctx.add_system(STAGE, reads_alpha_again);
		ctx.add_system(STAGE, writes_beta);
		ctx.add_system(STAGE, writes_alpha);
	}));
	let runner = app.finish().expect("plan");
	let plan = runner.plan(STAGE).expect("stage");
	assert_eq!(plan.waves.len(), 2);
	assert_eq!(plan.waves[0].len(), 3);
	assert_eq!(runner.system_name(STAGE, plan.waves[1][0]), Some("setup::writes_alpha"));
}

#[test]
fn conflicting_systems_keep_registration_order_on_the_serial_path_and_by_waves() {
	for by_waves in [false, true] {
		let mut app = app_with_log();
		app.add_plugin(plugin::<P>(|ctx| {
			ctx.add_system(STAGE, first);
			ctx.add_system(STAGE, second);
		}));
		let mut runner = app.finish().expect("plan");
		if by_waves {
			runner.tick_by_waves();
		} else {
			runner.tick();
		}
		assert_eq!(log_of(&runner), vec!["first", "second"]);
	}
}

#[test]
fn ordering_sets_reorder_a_conflicting_pair_across_plugins() {
	let mut app = app_with_log();
	app.add_plugin(plugin::<Left>(|ctx| {
		ctx.add_system(STAGE, first).after_set::<Last>();
	}));
	app.add_plugin(plugin::<Right>(|ctx| {
		ctx.add_system(STAGE, second).in_set::<Last>();
	}));
	let mut runner = app.finish().expect("plan");
	runner.tick();
	assert_eq!(log_of(&runner), vec!["second", "first"]);
}

#[test]
fn a_system_is_ordered_against_one_function_by_its_type() {
	let mut app = app_with_log();
	app.add_plugin(plugin::<Left>(|ctx| {
		ctx.add_system(STAGE, first).after(second);
	}));
	app.add_plugin(plugin::<Right>(|ctx| {
		ctx.add_system(STAGE, second);
	}));
	let mut runner = app.finish().expect("plan");
	runner.tick();
	assert_eq!(log_of(&runner), vec!["second", "first"]);

	let mut app = app_with_log();
	app.add_plugin(plugin::<Left>(|ctx| {
		ctx.add_system(STAGE, first);
	}));
	app.add_plugin(plugin::<Right>(|ctx| {
		ctx.add_system(STAGE, second).before(first);
	}));
	let mut runner = app.finish().expect("plan");
	runner.tick();
	assert_eq!(log_of(&runner), vec!["second", "first"]);
}

/// The log after one tick of the app.
fn log_after_one_tick(app: App) -> Vec<&'static str> {
	let mut runner = app.finish().expect("plan");
	runner.tick();
	log_of(&runner)
}

#[test]
fn a_replacement_takes_the_place_of_a_system_and_the_ordering_that_named_it() {
	// the replaced system and one ordered after it are in one plugin; the replacement comes from another
	for replacement_first in [false, true] {
		let mut app = app_with_log();
		let old = plugin::<Left>(|ctx| {
			ctx.add_system(STAGE, first);
			ctx.add_system(STAGE, second).after(first);
		});
		let new = plugin::<Right>(|ctx| {
			ctx.add_system(STAGE, third).replaces(first);
		});
		if replacement_first {
			app.add_plugin(new).add_plugin(old);
		} else {
			app.add_plugin(old).add_plugin(new);
		}
		assert_eq!(log_after_one_tick(app), vec!["third", "second"], "{replacement_first}");
	}
}

#[test]
fn a_replacement_stands_where_the_replaced_system_stood_among_the_systems_it_conflicts_with() {
	// all four write the log, so their order is the reference order; the replacement of `second` is in a plugin of its own, added before
	// or after the one that holds the rest
	for replacement_first in [false, true] {
		let mut app = app_with_log();
		let vanilla = plugin::<Left>(|ctx| {
			ctx.add_system(STAGE, first);
			ctx.add_system(STAGE, second);
			ctx.add_system(STAGE, third);
		});
		let modded = plugin::<Right>(|ctx| {
			ctx.add_system(STAGE, fourth).replaces(second);
		});
		if replacement_first {
			app.add_plugin(modded).add_plugin(vanilla);
		} else {
			app.add_plugin(vanilla).add_plugin(modded);
		}
		assert_eq!(
			log_after_one_tick(app),
			vec!["first", "fourth", "third"],
			"replacement first: {replacement_first}"
		);
	}
}

#[test]
fn a_chain_of_replacements_collapses_onto_the_last_replacement() {
	let mut app = app_with_log();
	app.add_plugin(plugin::<P>(|ctx| {
		ctx.add_system(STAGE, first);
		ctx.add_system(STAGE, fourth).after(first);
	}));
	app.add_plugin(plugin::<Left>(|ctx| {
		ctx.add_system(STAGE, second).replaces(first);
	}));
	app.add_plugin(plugin::<Right>(|ctx| {
		ctx.add_system(STAGE, third).replaces(second);
	}));
	assert_eq!(log_after_one_tick(app), vec!["third", "fourth"]);
}

#[test]
fn a_replacement_inherits_the_sets_and_the_run_condition_of_the_replaced_system() {
	struct Gated;
	for on in [false, true] {
		let mut app = app_with_log();
		app.resources.insert(Switch(on));
		app.add_plugin(plugin::<Left>(|ctx| {
			ctx.add_system(STAGE, first)
				.in_set::<Gated>()
				.run_if(|r| r.read::<Switch>().is_some_and(|s| s.0));
			ctx.add_system(STAGE, third).after_set::<Gated>();
		}));
		app.add_plugin(plugin::<Right>(|ctx| {
			ctx.add_system(STAGE, second).replaces(first);
		}));
		let expected = if on {
			vec!["second", "third"]
		} else {
			vec!["third"]
		};
		assert_eq!(log_after_one_tick(app), expected, "switch {on}");
	}
}

#[test]
fn replacements_that_cannot_be_resolved_are_plan_errors() {
	let mut app = app_with_log();
	app.add_plugin(plugin::<P>(|ctx| {
		ctx.add_system(STAGE, first);
		ctx.add_system(STAGE, second).replaces(first);
		ctx.add_system(STAGE, third).replaces(first);
	}));
	assert_eq!(
		app.finish().err().expect("two replacements"),
		PlanError::TwoReplacements {
			replaced: "first",
			first: "setup::second".to_owned(),
			second: "setup::third".to_owned(),
		}
	);

	let mut app = app_with_log();
	app.add_plugin(plugin::<P>(|ctx| {
		ctx.add_system(STAGE, second).replaces(first);
	}));
	assert_eq!(
		app.finish().err().expect("nothing to replace"),
		PlanError::ReplacesNothing {
			system: "setup::second".to_owned(),
			replaced: "first",
		}
	);

	let mut app = app_with_log();
	app.add_plugin(plugin::<P>(|ctx| {
		ctx.add_system(STAGE, first).replaces(second);
		ctx.add_system(STAGE, second).replaces(first);
	}));
	assert_eq!(
		app.finish().err().expect("ring"),
		PlanError::ReplacementCycle {
			systems: vec!["setup::first".to_owned(), "setup::second".to_owned()]
		}
	);

	let mut app = App::new(&[STAGE, TestStage::Other]);
	app.resources.insert(Log::default());
	app.add_plugin(plugin::<P>(|ctx| {
		ctx.add_system(STAGE, first);
		ctx.add_system(TestStage::Other, second).replaces(first);
	}));
	assert_eq!(
		app.finish().err().expect("other stage"),
		PlanError::ReplacementInOtherStage {
			system: "setup::second".to_owned(),
			replaced: "setup::first".to_owned(),
		}
	);
}

/// Three vanilla systems that all write the log (so their order is the reference order) in a plugin of their own, then the mods
/// `mods` adds after the boundary.
fn app_with_mods(mods: impl FnOnce(&mut App)) -> App {
	let mut app = app_with_log();
	app.add_plugin(plugin::<Left>(|ctx| {
		ctx.add_system(STAGE, first);
		ctx.add_system(STAGE, second);
		ctx.add_system(STAGE, third);
	}));
	app.begin_mods();
	mods(&mut app);
	app
}

#[test]
fn a_mod_system_without_ordering_goes_after_the_vanilla_systems_it_conflicts_with() {
	let app = app_with_mods(|app| {
		app.add_plugin(plugin::<Right>(|ctx| {
			ctx.add_system(STAGE, fourth);
		}));
	});
	assert_eq!(log_after_one_tick(app), vec!["first", "second", "third", "fourth"]);
}

#[test]
fn a_mod_system_ordered_between_two_vanilla_systems_fits_between_them() {
	// without the rule, `second` would wait for `fourth` and `third` would run before both
	let app = app_with_mods(|app| {
		app.add_plugin(plugin::<Right>(|ctx| {
			ctx.add_system(STAGE, fourth).after(first).before(second);
		}));
	});
	assert_eq!(log_after_one_tick(app), vec!["first", "fourth", "second", "third"]);
}

#[test]
fn a_mod_before_a_system_with_other_predecessors_leaves_the_vanilla_order_alone() {
	// `third` follows `first` and sits behind `second` in the vanilla order; the mod must run before `third` and after `first`
	let mut app = app_with_log();
	app.add_plugin(plugin::<Left>(|ctx| {
		ctx.add_system(STAGE, first);
		ctx.add_system(STAGE, second);
		ctx.add_system(STAGE, third).after(first);
		ctx.add_system(STAGE, fourth);
	}));
	app.begin_mods();
	app.add_plugin(plugin::<Right>(|ctx| {
		ctx.add_system(STAGE, fifth).after(first).before(third);
	}));
	assert_eq!(log_after_one_tick(app), vec!["first", "second", "fifth", "third", "fourth"]);
}

#[test]
fn plugins_added_before_the_boundary_are_vanilla_even_when_they_order_each_other_oddly() {
	// the same plugin added before `begin_mods` is part of the vanilla order, and the result is today's: `second` waits for `fourth`
	let mut app = app_with_log();
	app.add_plugin(plugin::<Left>(|ctx| {
		ctx.add_system(STAGE, first);
		ctx.add_system(STAGE, second);
		ctx.add_system(STAGE, third);
	}));
	app.add_plugin(plugin::<Right>(|ctx| {
		ctx.add_system(STAGE, fourth).after(first).before(second);
	}));
	app.begin_mods().begin_mods();
	assert_eq!(log_after_one_tick(app), vec!["first", "third", "fourth", "second"]);
}

#[test]
fn a_mod_ordering_that_cannot_fit_is_refused_naming_the_mod_and_the_two_vanilla_systems() {
	let app = app_with_mods(|app| {
		app.add_plugin(plugin::<Right>(|ctx| {
			ctx.add_system(STAGE, fourth).after(third).before(first);
		}));
	});
	assert_eq!(
		app.finish().err().expect("refused"),
		PlanError::ModReordersVanilla {
			system: "setup::fourth".to_owned(),
			first: "setup::first".to_owned(),
			second: "setup::second".to_owned(),
		}
	);
}

#[test]
fn a_cycle_among_vanilla_systems_alone_stays_an_ordering_cycle() {
	let mut app = app_with_log();
	app.add_plugin(plugin::<Left>(|ctx| {
		ctx.add_system(STAGE, first).after(second);
		ctx.add_system(STAGE, second).after(first);
	}));
	app.begin_mods();
	app.add_plugin(plugin::<Right>(|ctx| {
		ctx.add_system(STAGE, third);
	}));
	assert!(matches!(app.finish().err().expect("cycle"), PlanError::OrderingCycle { .. }));
}

#[test]
fn a_chain_of_mod_replacements_stands_in_the_slot_of_the_vanilla_system() {
	// `fifth` replaces `fourth`, which replaces `first`; the slot of `first` is kept whatever else the mods order
	let app = app_with_mods(|app| {
		app.add_plugin(plugin::<Right>(|ctx| {
			ctx.add_system(STAGE, fourth).replaces(first);
		}));
		app.add_plugin(plugin::<P>(|ctx| {
			ctx.add_system(STAGE, fifth).replaces(fourth);
		}));
	});
	assert_eq!(log_after_one_tick(app), vec!["fifth", "second", "third"]);
}

#[test]
fn a_mod_replacement_that_asks_to_leave_its_slot_is_refused() {
	let app = app_with_mods(|app| {
		app.add_plugin(plugin::<Right>(|ctx| {
			ctx.add_system(STAGE, fourth).replaces(first).after(third);
		}));
	});
	assert!(matches!(
		app.finish().err().expect("refused"),
		PlanError::ModReordersVanilla { system, .. } if system == "setup::fourth"
	));
}

#[test]
fn a_mod_replacement_keeps_the_slot_when_a_mod_system_is_ordered_around_it() {
	let app = app_with_mods(|app| {
		app.add_plugin(plugin::<Right>(|ctx| {
			ctx.add_system(STAGE, fourth).replaces(second);
			ctx.add_system(STAGE, fifth).after(first).before(fourth);
		}));
	});
	assert_eq!(log_after_one_tick(app), vec!["first", "fifth", "fourth", "third"]);
}

#[test]
fn a_stage_listed_twice_or_a_condition_on_a_stage_the_app_lacks_is_a_plan_error() {
	let app = App::new(&[STAGE, STAGE]);
	assert_eq!(
		app.finish().err().expect("listed twice"),
		PlanError::DuplicateStage {
			stage: "Update".to_owned()
		}
	);

	let mut app = App::new(&[STAGE]);
	app.run_stage_if(TestStage::Nowhere, |_| true);
	assert_eq!(
		app.finish().err().expect("no such stage"),
		PlanError::UnknownConditionStage {
			stage: "Nowhere".to_owned()
		}
	);
}

/// Runs a generated schedule on the serial fast path and on another way, and compares the state.
fn same_state_as_serial(
	cfg: SynthConfig,
	ticks: usize,
	prepare: impl Fn(&mut Runner),
	step: impl Fn(&mut Runner),
) {
	let schedule = Arc::new(SynthSchedule::generate(cfg));
	let serial_cells = new_cells(schedule.cell_count());
	let other_cells = new_cells(schedule.cell_count());
	let mut serial = build_runner(&schedule, Body::Mix, &serial_cells);
	let mut other = build_runner(&schedule, Body::Mix, &other_cells);
	prepare(&mut other);
	for _ in 0..ticks {
		serial.tick();
		step(&mut other);
	}
	assert_eq!(cells_hash(&serial_cells), cells_hash(&other_cells), "seed {}", cfg.seed);
}

fn on_generated_schedules(check: impl Fn(SynthConfig, usize)) {
	for seed in 1..=5 {
		check(SynthConfig::real(seed), 50);
	}
	for seed in 1..=2 {
		check(SynthConfig::stress(seed), 20);
	}
}

#[test]
fn the_serial_path_and_the_planned_wave_order_give_the_same_state() {
	on_generated_schedules(|cfg, ticks| {
		same_state_as_serial(cfg, ticks, |_| {}, |r| r.tick_by_waves());
	});
}

#[test]
fn the_pool_gives_the_state_of_the_serial_path_with_and_without_fusion() {
	for (executor, fuse) in
		[(Executor::Pool, true), (Executor::Pool, false), (Executor::Auto, true)]
	{
		on_generated_schedules(|cfg, ticks| {
			let prepare = |r: &mut Runner| {
				r.set_threads(4);
				r.set_fusion(fuse);
				r.set_executor(executor);
			};
			same_state_as_serial(cfg, ticks, prepare, |r| r.tick());
		});
	}
}

fn spawn_two(
	mut commands: Commands,
	mut count: ResMut<Count>,
) {
	commands.spawn((Alpha(1),));
	commands.spawn((Alpha(2),));
	count.0 += 100;
}

fn count_in_same_stage(
	mut q: Query<&Alpha>,
	mut count: ResMut<Count>,
) {
	count.0 += q.iter().count();
}

#[test]
fn commands_apply_at_the_boundary_after_the_stage() {
	let mut app = App::new(&[TestStage::Spawn, TestStage::After]);
	app.resources.insert(Count(0));
	app.add_plugin(plugin::<P>(|ctx| {
		ctx.add_system(TestStage::Spawn, spawn_two);
		ctx.add_system(TestStage::Spawn, count_in_same_stage).named("count_same_stage");
		ctx.add_system(TestStage::After, count_in_same_stage).named("count_next_stage");
	}));
	let mut runner = app.finish().expect("plan");
	runner.tick();
	// the stage's own counter ran before the boundary and saw none; the next stage saw both
	assert_eq!(runner.resources.read::<Count>().expect("count").0, 102);
	assert_eq!(runner.world.query::<&Alpha>().iter().count(), 2);
}

#[test]
fn a_spawned_entity_can_be_used_before_the_boundary() {
	fn spawn_then_tag(mut commands: Commands) {
		let e = commands.spawn((Alpha(1),));
		commands.insert_one(e, Beta(2));
	}
	let mut app = App::new(&[STAGE]);
	app.add_plugin(plugin::<P>(|ctx| {
		ctx.add_system(STAGE, spawn_then_tag);
	}));
	let mut runner = app.finish().expect("plan");
	runner.tick();
	assert_eq!(runner.world.query::<(&Alpha, &Beta)>().iter().count(), 1);
}

#[test]
fn plugins_are_built_after_their_dependencies_whatever_the_order_added() {
	let mut app = app_with_log();
	app.add_plugin(
		plugin::<NeedsBase>(|ctx| {
			ctx.add_system(STAGE, second);
		})
		.depending_on(deps![Setup<Base>]),
	);
	app.add_plugin(plugin::<Base>(|ctx| {
		ctx.add_system(STAGE, first);
	}));
	let mut runner = app.finish().expect("plan");
	runner.tick();
	assert_eq!(log_of(&runner), vec!["first", "second"]);
}

#[test]
fn a_plugin_can_provide_the_resource_that_a_dependent_plugin_needs() {
	let mut app = App::new(&[STAGE]);
	app.add_plugin(
		plugin::<User>(|ctx| {
			ctx.add_system(STAGE, |mut c: ResMut<Count>| c.0 += 1).named("bump");
		})
		.depending_on(deps![Setup<Provider>]),
	);
	app.add_plugin(plugin::<Provider>(|ctx| ctx.resources.insert(Count(10))));
	let mut runner = app.finish().expect("plan");
	runner.tick();
	assert_eq!(runner.resources.read::<Count>().expect("count").0, 11);
}

#[test]
fn plan_time_errors_name_the_problem() {
	let mut app = App::new(&[STAGE]);
	app.add_plugin(plugin::<P>(|ctx| {
		ctx.add_system(STAGE, first);
	}));
	let error = app.finish().err().expect("missing resource");
	assert!(
		matches!(&error, PlanError::MissingResource { system, resource }
			if system == "setup::first" && resource.ends_with("Log")),
		"{error}"
	);

	let mut app = App::new(&[STAGE]);
	app.add_plugin(plugin::<Left>(|_| {}).depending_on(deps![Gone]));
	assert_eq!(
		app.finish().err().expect("missing plugin"),
		PlanError::MissingDependency {
			plugin: PluginKey::of::<Setup<Left>>(),
			dependency: PluginKey::of::<Gone>(),
		}
	);

	let mut app = App::new(&[STAGE]);
	app.add_plugin(plugin::<Left>(|_| {}).depending_on(deps![Setup<Right>]));
	app.add_plugin(plugin::<Right>(|_| {}).depending_on(deps![Setup<Left>]));
	assert!(matches!(
		app.finish().err().expect("cycle"),
		PlanError::DependencyCycle { plugins } if plugins.len() == 2
	));

	let mut app = app_with_log();
	app.add_plugin(plugin::<P>(|ctx| {
		ctx.add_system(TestStage::Nowhere, first);
	}));
	assert_eq!(
		app.finish().err().expect("no stage"),
		PlanError::UnknownStage {
			stage: "Nowhere".to_owned()
		}
	);
}

fn produce(mut out: Out<Vec<u32>>) {
	out.extend([1, 2, 3]);
}

fn consume(
	numbers: In<Vec<u32>>,
	mut count: ResMut<Count>,
) {
	count.0 += numbers.iter().sum::<u32>() as usize;
}

#[test]
fn a_handoff_orders_its_consumer_after_its_producer() {
	let mut app = app_with_log();
	app.resources.insert(Count(0));
	// the consumer is registered first and still runs after the producer
	app.add_plugin(plugin::<P>(|ctx| {
		ctx.add_system(STAGE, consume);
		ctx.add_system(STAGE, produce);
	}));
	let mut runner = app.finish().expect("plan");
	assert_eq!(runner.order(STAGE)[..2], ["setup::produce", "setup::consume"]);
	runner.tick();
	runner.tick();
	assert_eq!(runner.resources.read::<Count>().expect("count").0, 12);
}

#[test]
fn handoff_errors_are_found_when_the_plan_is_built() {
	let mut app = app_with_log();
	app.resources.insert(Count(0));
	app.add_plugin(plugin::<P>(|ctx| {
		ctx.add_system(STAGE, consume);
	}));
	assert_eq!(
		app.finish().err().expect("no producer"),
		PlanError::NoProducer {
			system: "setup::consume".to_owned()
		}
	);

	let mut app = app_with_log();
	app.resources.insert(Count(0));
	app.add_plugin(plugin::<P>(|ctx| {
		ctx.add_system(STAGE, produce).named("one");
		ctx.add_system(STAGE, produce).named("two");
	}));
	assert!(matches!(
		app.finish().err().expect("two producers"),
		PlanError::TwoProducers { first, second }
			if first == "setup::one" && second == "setup::two"
	));

	let mut app = App::new(&[TestStage::Early, TestStage::Late]);
	app.resources.insert(Count(0));
	app.add_plugin(plugin::<P>(|ctx| {
		ctx.add_system(TestStage::Early, consume);
		ctx.add_system(TestStage::Late, produce);
	}));
	assert!(matches!(
		app.finish().err().expect("later producer"),
		PlanError::ProducedLater { system, stage: 0, producer, producer_stage: 1 }
			if system == "setup::consume" && producer == "setup::produce"
	));
}

#[derive(Default)]
struct Doubled(Vec<u64>);

impl pz_entities::Handoff for Doubled {
	fn clear(&mut self) {
		self.0.clear();
	}
}

fn double(numbers: In<Vec<u32>>) -> Doubled {
	Doubled(numbers.iter().map(|n| u64::from(*n) * 2).collect())
}

fn sum_doubled(
	doubled: In<Doubled>,
	mut count: ResMut<Count>,
) {
	count.0 += doubled.0.iter().sum::<u64>() as usize;
}

fn independent(mut other: ResMut<Other>) {
	other.0 += 1;
}

struct Other(u32);

fn handoff_app() -> App {
	let mut app = App::new(&[STAGE]);
	app.resources.insert(Count(0));
	app.resources.insert(Other(0));
	app.add_plugin(plugin::<P>(|ctx| {
		ctx.add_system(STAGE, produce);
		ctx.add_system(STAGE, independent);
		ctx.add_system(STAGE, double);
		ctx.add_system(STAGE, sum_doubled);
	}));
	app
}

#[test]
fn a_handoff_chain_is_fused_into_one_task_beside_independent_work() {
	let mut runner = handoff_app().finish().expect("plan");
	let tasks = &runner.plan(STAGE).expect("stage").tasks;
	let names: Vec<Vec<&str>> = tasks
		.chains
		.iter()
		.map(|chain| {
			chain.iter().map(|&n| bare(runner.system_name(STAGE, n).expect("name"))).collect()
		})
		.collect();
	assert_eq!(names, vec![vec!["produce", "double", "sum_doubled"], vec!["independent"]]);
	assert_eq!(tasks.widest_wave(), 2);
	runner.set_executor(Executor::Pool);
	runner.tick();
	runner.tick();
	assert_eq!(runner.resources.read::<Count>().expect("count").0, 24);
	assert_eq!(runner.resources.read::<Other>().expect("other").0, 2);
	let stats = runner.handoff_stats();
	assert_eq!(stats.len(), 2);
	let doubled = runner.handoff_stats_of::<Vec<u32>>().expect("the Vec<u32> handoff");
	assert_eq!(doubled.produced, 2);
	assert!(runner.handoff_stats_of::<Vec<bool>>().is_none());
	assert!(stats.iter().all(|s| s.produced == 2 && s.taken_fused == 2 && s.taken_split == 0));
	// with fusion off the chain is three tasks and the same takes are counted as split
	runner.set_fusion(false);
	assert!(runner.handoff_stats().iter().all(|s| s.taken_fused == 0 && s.taken_split == 2));
	runner.tick();
	assert_eq!(runner.resources.read::<Count>().expect("count").0, 36);
}

#[test]
fn exclusive_systems_get_the_world_and_run_alone_in_every_executor() {
	for executor in [Executor::Serial, Executor::Pool] {
		let mut app = App::new(&[STAGE]);
		app.resources.insert(Count(0));
		app.add_plugin(plugin::<P>(|ctx| {
			ctx.add_system(STAGE, |mut c: ResMut<Count>| c.0 += 1).named("before");
			ctx.add_exclusive(STAGE, |world, resources| {
				world.spawn((Alpha(7),));
				resources.write::<Count>().expect("count").0 *= 10;
			})
			.named("reshape");
			ctx.add_system(STAGE, |mut c: ResMut<Count>, mut q: Query<&Alpha>| {
				c.0 += q.iter().count();
			})
			.named("after");
		}));
		let mut runner = app.finish().expect("plan");
		let widest = runner.plan(STAGE).expect("stage").waves.iter().map(Vec::len).max();
		assert_eq!(widest, Some(1));
		runner.set_executor(executor);
		runner.tick();
		// (0 + 1) * 10, then one Alpha counted
		assert_eq!(runner.resources.read::<Count>().expect("count").0, 11, "{executor:?}");
	}
}

#[test]
fn local_state_belongs_to_one_system_and_lasts_between_runs() {
	fn count_runs(
		mut runs: Local<u32>,
		mut log: ResMut<Count>,
	) {
		*runs += 1;
		log.0 += *runs as usize;
	}
	let mut app = App::new(&[STAGE]);
	app.resources.insert(Count(0));
	app.add_plugin(plugin::<P>(|ctx| {
		ctx.add_system(STAGE, count_runs).named("one");
		ctx.add_system(STAGE, count_runs).named("two");
	}));
	let mut runner = app.finish().expect("plan");
	for _ in 0..3 {
		runner.tick();
	}
	// each instance counts 1, 2, 3 on its own
	assert_eq!(runner.resources.read::<Count>().expect("count").0, 12);
}

struct Switch(bool);

#[test]
fn conditions_switch_a_system_or_a_stage_off_in_every_executor() {
	for executor in [Executor::Serial, Executor::Pool] {
		let mut app = App::new(&[TestStage::A, TestStage::B]);
		app.resources.insert(Count(0));
		app.resources.insert(Switch(false));
		app.add_plugin(plugin::<P>(|ctx| {
			ctx.add_system(TestStage::A, |mut c: ResMut<Count>| c.0 += 1).named("always");
			ctx.add_system(TestStage::A, |mut c: ResMut<Count>| c.0 += 10)
				.named("gated")
				.run_if(|r| r.read::<Switch>().is_some_and(|s| s.0));
			ctx.add_system(TestStage::B, |mut c: ResMut<Count>| c.0 += 100).named("stage_gated");
		}));
		app.run_stage_if(TestStage::B, |r| r.read::<Switch>().is_some_and(|s| s.0));
		let mut runner = app.finish().expect("plan");
		runner.set_executor(executor);
		runner.tick();
		assert_eq!(runner.resources.read::<Count>().expect("count").0, 1);
		runner.resources.write::<Switch>().expect("switch").0 = true;
		runner.tick();
		assert_eq!(runner.resources.read::<Count>().expect("count").0, 112, "{executor:?}");
	}
}

fn time_log(
	time: Res<Time>,
	mut log: ResMut<Vec<(u64, f64)>>,
) {
	log.push((time.ticks(), time.delta()));
}

fn time_app() -> Runner {
	let mut app = App::new(&[STAGE]);
	app.resources.insert(Vec::<(u64, f64)>::new());
	app.add_plugin(plugin::<P>(|ctx| {
		ctx.add_system(STAGE, time_log);
	}));
	app.finish().expect("plan")
}

#[test]
fn the_fixed_step_loop_runs_whole_ticks_and_the_clock_counts_them() {
	let mut runner = time_app();
	runner.set_stepping(Stepping::Fixed {
		tick_rate: 10.0,
		max_catch_up: 3,
	});
	let frame = runner.run_frame(Duration::from_millis(250));
	assert_eq!(frame.ticks_run, 2);
	assert!((frame.alpha - 0.5).abs() < 1e-9);
	assert_eq!(runner.run_frame(Duration::from_secs(2)).ticks_run, 3);
	let log = runner.resources.read::<Vec<(u64, f64)>>().expect("log").clone();
	assert_eq!(log.iter().map(|e| e.0).collect::<Vec<_>>(), vec![0, 1, 2, 3, 4]);
	assert!(log.iter().all(|e| (e.1 - 0.1).abs() < 1e-12));
	let time = runner.resources.read::<Time>().expect("time");
	assert_eq!(time.ticks(), 5);
	assert!((time.elapsed() - 0.5).abs() < 1e-9);
}

#[test]
fn the_variable_step_loop_runs_one_tick_per_frame_of_the_frame_time() {
	let mut runner = time_app();
	runner.set_stepping(Stepping::Variable {
		max_delta: 0.05,
	});
	runner.resources.write::<Time>().expect("time").set_game_scale(60.0);
	for millis in [20, 100] {
		assert_eq!(runner.run_frame(Duration::from_millis(millis)).ticks_run, 1);
	}
	let log = runner.resources.read::<Vec<(u64, f64)>>().expect("log").clone();
	assert!((log[0].1 - 0.02).abs() < 1e-12 && (log[1].1 - 0.05).abs() < 1e-12);
	let time = runner.resources.read::<Time>().expect("time");
	assert!((time.game_seconds() - 4.2).abs() < 1e-9);
}

struct Movement;

impl Plugin for Movement {
	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		ctx.add_system(STAGE, writes_alpha);
		ctx.add_system(STAGE, writes_alpha).named("writes_alpha_again");
		ctx.add_system(STAGE, |_: Query<&mut Beta>| {}).named("closure");
	}
}

#[test]
fn names_come_from_types_and_are_shown_with_the_plugin() {
	let mut app = App::new(&[STAGE]);
	app.add_plugin(Movement);
	let runner = app.finish().expect("plan");
	assert_eq!(
		runner.order(STAGE),
		["movement::writes_alpha", "movement::writes_alpha_again", "movement::closure"]
	);
	assert_eq!(PluginKey::of::<Movement>().to_string(), "scheduler::Movement");
	assert_eq!(PluginKey::of::<Setup<P>>().to_string(), "scheduler::Setup");
}

#[test]
fn two_systems_with_one_name_in_a_plugin_are_a_plan_error() {
	let mut app = App::new(&[STAGE, TestStage::Other]);
	app.add_plugin(plugin::<P>(|ctx| {
		ctx.add_system(STAGE, writes_alpha);
		ctx.add_system(TestStage::Other, writes_alpha);
	}));
	assert_eq!(
		app.finish().err().expect("same name twice"),
		PlanError::DuplicateSystemName {
			plugin: PluginKey::of::<Setup<P>>(),
			name: "setup::writes_alpha".to_owned(),
		}
	);

	let mut app = App::new(&[STAGE]);
	app.add_plugin(plugin::<P>(|ctx| {
		ctx.add_system(STAGE, |_: Query<&Alpha>| {});
		ctx.add_system(STAGE, |_: Query<&Beta>| {});
	}));
	assert!(matches!(
		app.finish().err().expect("unnamed closures"),
		PlanError::DuplicateSystemName { name, .. } if name.contains("closure")
	));

	let mut app = App::new(&[STAGE]);
	app.add_plugin(plugin::<P>(|ctx| {
		ctx.add_exclusive(STAGE, |_, _| {}).named("a");
		ctx.add_exclusive(STAGE, |_, _| {}).named("a");
	}));
	assert!(matches!(
		app.finish().err().expect("exclusive twice"),
		PlanError::DuplicateSystemName { name, .. } if name == "setup::a"
	));
}

#[test]
fn a_plugin_type_added_twice_is_a_plan_error() {
	let mut app = App::new(&[STAGE]);
	app.add_plugin(Movement);
	app.add_plugin(Movement);
	assert_eq!(
		app.finish().err().expect("twice"),
		PlanError::PluginAddedTwice {
			plugin: PluginKey::of::<Movement>()
		}
	);
}

#[test]
fn numbered_keys_tell_instances_of_one_generated_plugin_apart() {
	assert_ne!(PluginKey::numbered::<Movement>(1), PluginKey::numbered::<Movement>(2));
	assert_eq!(PluginKey::numbered::<Movement>(0), PluginKey::of::<Movement>());
}

#[test]
fn an_optional_resource_is_none_when_missing_and_declares_access_when_present() {
	fn read_extra(
		extra: Option<Res<Count>>,
		mut seen: ResMut<Vec<Option<usize>>>,
	) {
		seen.push(extra.map(|count| count.0));
	}
	fn bump_extra(extra: Option<ResMut<Count>>) {
		if let Some(mut count) = extra {
			count.0 += 1;
		}
	}
	for with_resource in [false, true] {
		let mut app = App::new(&[STAGE]);
		app.resources.insert(Vec::<Option<usize>>::new());
		if with_resource {
			app.resources.insert(Count(5));
		}
		app.add_plugin(plugin::<P>(|ctx| {
			ctx.add_system(STAGE, read_extra);
			ctx.add_system(STAGE, bump_extra);
		}));
		let mut runner = app.finish().expect("plan");
		let edges = runner.plan(STAGE).expect("stage").edges.len();
		runner.tick();
		runner.tick();
		let seen = runner.resources.read::<Vec<Option<usize>>>().expect("seen").clone();
		if with_resource {
			assert_eq!(edges, 1, "the reader and the writer of Count are ordered");
			assert_eq!(seen, vec![Some(5), Some(6)]);
		} else {
			assert_eq!(edges, 0, "nothing is declared for a missing resource");
			assert_eq!(seen, vec![None, None]);
		}
	}
}

#[test]
fn an_exclusive_system_can_take_a_handoff_and_runs_after_its_producer() {
	for executor in [Executor::Serial, Executor::Pool] {
		let mut app = App::new(&[STAGE]);
		app.resources.insert(Count(0));
		app.add_plugin(plugin::<P>(|ctx| {
			// registered first, and still ordered after the producer by the handoff
			ctx.add_exclusive(STAGE, |world, resources| {
				let numbers = resources.handoff::<Vec<u32>>().expect("the slot exists");
				resources.write::<Count>().expect("count").0 +=
					numbers.iter().sum::<u32>() as usize;
				world.spawn((Alpha(numbers.len() as u32),));
			})
			.named("take")
			.takes::<Vec<u32>>();
			ctx.add_system(STAGE, produce);
		}));
		let mut runner = app.finish().expect("plan");
		assert_eq!(runner.order(STAGE), ["setup::produce", "setup::take"]);
		runner.set_executor(executor);
		runner.tick();
		assert_eq!(runner.resources.read::<Count>().expect("count").0, 6, "{executor:?}");
		assert_eq!(runner.world.query::<&Alpha>().iter().count(), 1);
		let stats = runner.handoff_stats();
		assert_eq!(stats.len(), 1);
		assert_eq!((stats[0].produced, stats[0].taken_fused + stats[0].taken_split), (1, 1));
	}
}

#[test]
fn an_exclusive_system_taking_a_handoff_nobody_produces_is_a_plan_error() {
	let mut app = App::new(&[STAGE]);
	app.add_plugin(plugin::<P>(|ctx| {
		ctx.add_exclusive(STAGE, |_, _| {}).named("take").takes::<Vec<u32>>();
	}));
	assert!(matches!(
		app.finish().err().expect("no producer"),
		PlanError::NoProducer { system } if system == "setup::take"
	));
}

/// The plan of a stage made from its plugins' graphs, the plan of one graph that holds every system, and the
/// plan the runner made by building the plugins.
fn plans_of_a_generated_schedule(cfg: SynthConfig) {
	let schedule = Arc::new(SynthSchedule::generate(cfg));
	let runner = build_runner(&schedule, Body::Empty, &new_cells(schedule.cell_count()));
	for (stage, plugins) in schedule.specs().into_iter().enumerate() {
		let flat: Vec<_> = plugins.iter().flatten().cloned().collect();
		let locals: Vec<LocalGraph> = plugins.into_iter().map(LocalGraph::compile).collect();
		let federated = plan_federated(&locals).expect("plan");
		let single = plan_federated(&[LocalGraph::compile(flat)]).expect("plan");
		assert_eq!(federated, single, "stage {stage}, seed {}", cfg.seed);
		assert_eq!(
			runner.plan(StageId(stage)),
			Some(&federated),
			"stage {stage}, seed {}",
			cfg.seed
		);
	}
}

#[test]
fn generated_schedules_plan_alike_from_one_graph_many_graphs_and_plugins() {
	for seed in 1..=5 {
		plans_of_a_generated_schedule(SynthConfig::real(seed));
	}
	for seed in 1..=2 {
		plans_of_a_generated_schedule(SynthConfig::stress(seed));
	}
}
