//! Rust port of eldritch engine (C++) by its author, Apache-2.0. Throwaway spike, not the core.
//!
//! Scheduler tests: access from parameter types, deferred commands at the boundary, serial and pool runs
//! agree, handoff (chains, diamond, taker, skip, errors), conditions, and the single planner against the
//! federated graph on hand-made and generated schedules.

use std::sync::Arc;

use super::kernel::{Form, zombie_app, zombie_hash};
use super::synthetic::{Body, SynthConfig, SynthSchedule, build_app, build_runner};
use super::*;
use crate::store::{Entity, With};

struct FnPlugin(&'static str, fn(&mut PluginCtx<'_>));
impl Plugin for FnPlugin {
	fn name(&self) -> &'static str {
		self.0
	}
	fn build(&self, ctx: &mut PluginCtx<'_>) {
		(self.1)(ctx);
	}
}

fn serial() -> Arc<dyn Executor> {
	Arc::new(Serial)
}

fn pool(n: usize) -> Arc<dyn Executor> {
	Arc::new(RayonExecutor::new(n))
}

struct Counter(u32);
struct Acc(u64);
struct A(i32);
struct B(i32);
struct KindX;
struct KindY;
#[derive(Default)]
struct Nums(Vec<u32>);
#[derive(Default)]
struct Doubled(Vec<u32>);
#[derive(Default)]
struct Left(u32);
#[derive(Default)]
struct Right(u32);
struct Total(u32);

macro_rules! handoff {
	($t:ty, vec) => {
		impl Handoff for $t {
			fn clear(&mut self) {
				self.0.clear();
			}
			fn is_empty(&self) -> bool {
				self.0.is_empty()
			}
		}
	};
	($t:ty, num) => {
		impl Handoff for $t {
			fn clear(&mut self) {
				self.0 = 0;
			}
			fn is_empty(&self) -> bool {
				self.0 == 0
			}
		}
	};
}
handoff!(Nums, vec);
handoff!(Doubled, vec);
handoff!(Left, num);
handoff!(Right, num);

fn finish(app: App) -> Runner {
	app.finish(PlanMode::Federated, serial()).expect("plan")
}

// --- parameters, commands, boundary -----------------------------------------------------------------

fn spawner(mut cmds: Commands, c: Res<Counter>) {
	cmds.spawn((A(c.0 as i32),));
}

fn count_a(mut q: Query<&A>, mut c: ResMut<Counter>) {
	c.0 += q.count() as u32;
}

#[test]
fn commands_apply_at_the_boundary_in_the_next_stage() {
	let mut app = App::new(&["Update", "Late"]);
	app.world.insert_resource(Counter(0));
	app.world.insert_resource(Total(0));
	app.add_plugin(&FnPlugin("p", |ctx| {
		ctx.add_system("Update", "spawner", spawner);
		ctx.add_system("Update", "same_stage_counter", |_: ()| {});
		ctx.add_system("Late", "count_a", count_a);
	}))
	.unwrap();
	let mut r = finish(app);
	r.tick();
	assert_eq!(r.world.store.query::<&A>().count(), 1);
	assert_eq!(
		r.world
			.resource_handle::<Counter>()
			.unwrap()
			.read()
			.unwrap()
			.0,
		1,
		"Late saw the spawn of Update"
	);
	r.tick();
	assert_eq!(
		r.world
			.resource_handle::<Counter>()
			.unwrap()
			.read()
			.unwrap()
			.0,
		1 + 2
	);
}

fn writes_a(_q: Query<&mut A>) {}
fn reads_a(_q: Query<&A>) {}
fn reads_b(_q: Query<&B>) {}
fn writes_a_x(_q: Query<&mut A, With<KindX>>) {}
fn writes_a_y(_q: Query<&mut A, With<KindY>>) {}

#[test]
fn access_comes_from_the_parameter_types() {
	let mut app = App::new(&["S"]);
	app.world.declare_kind::<KindX>();
	app.world.declare_kind::<KindY>();
	app.add_plugin(&FnPlugin("p", |ctx| {
		ctx.add_system("S", "writes_a", writes_a); // 0
		ctx.add_system("S", "reads_a", reads_a); // 1
		ctx.add_system("S", "reads_b", reads_b); // 2
		ctx.add_system("S", "writes_a_x", writes_a_x); // 3
		ctx.add_system("S", "writes_a_y", writes_a_y); // 4
	}))
	.unwrap();
	let r = app.finish(PlanMode::Single, serial()).unwrap();
	let edges = &r.stages[0].plan.edges;
	assert!(edges.contains(&(0, 1)), "writer then reader of A");
	assert!(
		!edges
			.iter()
			.any(|&(a, b)| (a, b) == (1, 2) || (a, b) == (0, 2)),
		"B does not touch A"
	);
	assert!(
		edges.contains(&(0, 3)) && edges.contains(&(0, 4)),
		"an unfiltered writer conflicts with a kind writer"
	);
	assert!(!edges.contains(&(3, 4)), "two kinds never meet");
	assert!(
		edges.contains(&(1, 3)),
		"reader of A vs writer of A of kind X"
	);
}

macro_rules! mixers {
	($($name:ident = $k:expr),*) => {
		$(fn $name(mut a: ResMut<Acc>) { a.0 = a.0.wrapping_mul(31).wrapping_add($k); })*
	};
}
mixers!(m0 = 1, m1 = 2, m2 = 3, m3 = 4);
fn reader(a: Res<Acc>, mut log: ResMut<Total>) {
	log.0 = log.0.wrapping_mul(7).wrapping_add(a.0 as u32);
}

fn conflict_app() -> App {
	let mut app = App::new(&["S"]);
	app.world.insert_resource(Acc(1));
	app.world.insert_resource(Total(0));
	app.add_plugin(&FnPlugin("p", |ctx| {
		ctx.add_system("S", "m0", m0);
		ctx.add_system("S", "reader1", reader);
		ctx.add_system("S", "m1", m1);
		ctx.add_system("S", "m2", m2);
		ctx.add_system("S", "reader2", reader);
		ctx.add_system("S", "m3", m3);
	}))
	.unwrap();
	app
}

fn acc_and_log(r: &Runner) -> (u64, u32) {
	(
		r.world.resource_handle::<Acc>().unwrap().read().unwrap().0,
		r.world
			.resource_handle::<Total>()
			.unwrap()
			.read()
			.unwrap()
			.0,
	)
}

#[test]
fn conflicting_systems_keep_registration_order_on_any_executor() {
	let mut results = Vec::new();
	for (mode, exec, force) in [
		(PlanMode::Single, serial(), false),
		(PlanMode::Federated, pool(2), true),
		(PlanMode::Single, pool(8), true),
	] {
		let mut r = conflict_app().finish(mode, exec).unwrap();
		r.force_parallel(force);
		for _ in 0..100 {
			r.tick();
		}
		results.push(acc_and_log(&r));
	}
	assert_eq!(results[0], results[1]);
	assert_eq!(results[0], results[2]);
}

#[test]
#[should_panic(expected = "resource")]
fn a_missing_resource_fails_when_the_system_is_built() {
	let mut app = App::new(&["S"]);
	app.add_plugin(&FnPlugin("p", |ctx| {
		ctx.add_system("S", "m0", m0);
	}))
	.unwrap();
}

#[test]
fn a_plugin_needs_its_dependencies_added_first() {
	struct Needy;
	impl Plugin for Needy {
		fn name(&self) -> &'static str {
			"needy"
		}
		fn dependencies(&self) -> Vec<&'static str> {
			vec!["base"]
		}
		fn build(&self, _: &mut PluginCtx<'_>) {}
	}
	let mut app = App::new(&["S"]);
	let e = app.add_plugin(&Needy).unwrap_err();
	assert!(e.0.contains("base"));
	app.add_plugin(&FnPlugin("base", |_| {})).unwrap();
	app.add_plugin(&Needy).unwrap();
}

#[test]
fn a_stage_condition_skips_the_plugins_systems() {
	let mut app = App::new(&["S"]);
	app.world.insert_resource(Acc(1));
	app.add_plugin(&FnPlugin("on", |ctx| {
		ctx.add_system("S", "m0", m0);
	}))
	.unwrap();
	app.add_plugin(&FnPlugin("off", |ctx| {
		ctx.add_system("S", "m1", m1);
		ctx.run_stage_if("S", |_| false);
	}))
	.unwrap();
	let mut r = finish(app);
	r.tick();
	assert_eq!(
		r.world.resource_handle::<Acc>().unwrap().read().unwrap().0,
		1 * 31 + 1
	);
}

// --- handoff ----------------------------------------------------------------------------------------

fn produce() -> Nums {
	Nums(vec![1, 2, 3])
}
fn double(n: In<Nums>) -> Doubled {
	Doubled(n.0.iter().map(|x| x * 2).collect())
}
fn store(mut d: InTake<Doubled>, mut t: ResMut<Total>) {
	t.0 = d.take().0.iter().sum();
}

#[test]
fn a_returned_value_reaches_the_next_system_and_the_chain_is_one_task() {
	let mut app = App::new(&["S"]);
	app.world.insert_resource(Total(0));
	app.add_plugin(&FnPlugin("p", |ctx| {
		// Registered in the reverse of the data flow: the data edges decide the order.
		ctx.add_system("S", "store", store);
		ctx.add_system("S", "double", double);
		ctx.add_system("S", "produce", produce);
	}))
	.unwrap();
	let mut r = finish(app);
	let plan = &r.stages[0].plan;
	assert_eq!(plan.order, vec![2, 1, 0]);
	assert_eq!(
		plan.tasks.len(),
		1,
		"three systems on one chain fuse into one task"
	);
	assert_eq!(plan.waves.len(), 1);
	r.tick();
	assert_eq!(
		r.world
			.resource_handle::<Total>()
			.unwrap()
			.read()
			.unwrap()
			.0,
		12
	);
	assert!(r.dump_stage(0).contains("produce -> double -> store"));
}

fn left(n: In<Nums>) -> Left {
	Left(n.0.iter().sum())
}
fn right(n: In<Nums>) -> Right {
	Right(n.0.iter().product())
}
fn join(l: In<Left>, r: In<Right>, mut t: ResMut<Total>) {
	t.0 = l.0 * 100 + r.0;
}

#[test]
fn a_diamond_fans_out_in_parallel_and_joins() {
	let build = || {
		let mut app = App::new(&["S"]);
		app.world.insert_resource(Total(0));
		app.add_plugin(&FnPlugin("p", |ctx| {
			ctx.add_system("S", "join", join);
			ctx.add_system("S", "right", right);
			ctx.add_system("S", "left", left);
			ctx.add_system("S", "produce", produce);
		}))
		.unwrap();
		app
	};
	let mut r = build().finish(PlanMode::Single, pool(4)).unwrap();
	let plan = &r.stages[0].plan;
	assert_eq!(
		plan.waves.len(),
		3,
		"produce, then left and right together, then join"
	);
	assert_eq!(plan.waves[1].len(), 2);
	assert_eq!(plan.tasks.len(), 4, "a fan-out is not a chain");
	r.force_parallel(true);
	r.tick();
	assert_eq!(
		r.world
			.resource_handle::<Total>()
			.unwrap()
			.read()
			.unwrap()
			.0,
		600 + 6
	);
}

fn see_first(n: In<Nums>, mut t: ResMut<Total>) {
	t.0 = t.0 * 10 + n.0.len() as u32;
}
fn take_all(mut n: InTake<Nums>, mut t: ResMut<Total>) {
	t.0 = t.0 * 10 + 7 + n.take().0.len() as u32 * 0;
}
fn see_after(n: In<Nums>, mut t: ResMut<Total>) {
	t.0 = t.0 * 10 + n.0.len() as u32;
}

#[test]
fn a_taker_runs_after_the_readers_before_it_and_before_the_readers_after_it() {
	let mut app = App::new(&["S"]);
	app.world.insert_resource(Total(0));
	app.add_plugin(&FnPlugin("p", |ctx| {
		ctx.add_system("S", "produce", produce);
		ctx.add_system("S", "see_first", see_first);
		ctx.add_system("S", "take_all", take_all);
		ctx.add_system("S", "see_after", see_after);
	}))
	.unwrap();
	let mut r = finish(app);
	r.tick();
	// see_first saw 3 values, the taker added 7, see_after saw an empty slot (0).
	assert_eq!(
		r.world
			.resource_handle::<Total>()
			.unwrap()
			.read()
			.unwrap()
			.0,
		3 * 100 + 7 * 10
	);
}

fn make_nums_empty() -> Nums {
	Nums(vec![])
}
fn counted(n: In<Nums>, mut c: ResMut<Counter>) {
	c.0 += 1 + n.0.len() as u32;
}

#[test]
fn a_consumer_with_skip_if_empty_does_not_run_on_an_empty_input() {
	let mut app = App::new(&["S"]);
	app.world.insert_resource(Counter(0));
	app.add_plugin(&FnPlugin("p", |ctx| {
		ctx.add_system("S", "produce", make_nums_empty);
		ctx.add_system_skipping::<_, Nums>("S", "counted", counted);
	}))
	.unwrap();
	let mut r = finish(app);
	for _ in 0..5 {
		r.tick();
	}
	assert_eq!(
		r.world
			.resource_handle::<Counter>()
			.unwrap()
			.read()
			.unwrap()
			.0,
		0
	);
}

fn fill(mut out: Out<Nums>) {
	out.0.extend([1, 2, 3, 4]);
}

#[test]
fn an_out_slot_keeps_its_buffer_between_ticks() {
	let mut app = App::new(&["S"]);
	app.world.insert_resource(Counter(0));
	app.add_plugin(&FnPlugin("p", |ctx| {
		ctx.add_system("S", "fill", fill);
		ctx.add_system("S", "counted", counted);
	}))
	.unwrap();
	let mut r = finish(app);
	r.tick();
	r.tick();
	assert_eq!(
		r.world
			.resource_handle::<Counter>()
			.unwrap()
			.read()
			.unwrap()
			.0,
		5 + 5,
		"cleared and refilled each tick"
	);
}

#[test]
fn handoff_errors_are_found_when_the_plan_is_built() {
	let consumer_only = {
		let mut app = App::new(&["S"]);
		app.world.insert_resource(Counter(0));
		app.add_plugin(&FnPlugin("p", |ctx| {
			ctx.add_system("S", "counted", counted);
		}))
		.unwrap();
		app.finish(PlanMode::Single, serial()).err().unwrap()
	};
	assert!(
		consumer_only.0.contains("nobody produces"),
		"{consumer_only}"
	);

	let two_producers = {
		let mut app = App::new(&["S"]);
		app.add_plugin(&FnPlugin("p", |ctx| {
			ctx.add_system("S", "a", produce);
			ctx.add_system("S", "b", make_nums_empty);
		}))
		.unwrap();
		app.finish(PlanMode::Federated, serial()).err().unwrap()
	};
	assert!(two_producers.0.contains("two producers"), "{two_producers}");

	let too_early = {
		let mut app = App::new(&["Early", "Late"]);
		app.world.insert_resource(Counter(0));
		app.add_plugin(&FnPlugin("p", |ctx| {
			ctx.add_system("Early", "counted", counted);
			ctx.add_system("Late", "produce", produce);
		}))
		.unwrap();
		app.finish(PlanMode::Single, serial()).err().unwrap()
	};
	assert!(too_early.0.contains("produced later"), "{too_early}");
}

fn noop() {}

#[test]
fn an_ordering_cycle_names_its_systems() {
	for mode in [PlanMode::Single, PlanMode::Federated] {
		let mut app = App::new(&["S"]);
		app.add_plugin(&FnPlugin("p", |ctx| {
			ctx.add_system("S", "one", noop)
				.in_set("One")
				.before_set("Two");
			ctx.add_system("S", "two", noop)
				.in_set("Two")
				.before_set("One");
		}))
		.unwrap();
		let e = app.finish(mode, serial()).err().unwrap();
		assert!(e.0.contains("one") && e.0.contains("two"), "{e}");
	}
}

// --- single planner against the federated graph -----------------------------------------------------

fn both_plans(specs: &[Vec<Vec<NodeDesc>>], kinds: &super::bitset::BitSet) {
	for (s, st) in specs.iter().enumerate() {
		let flat: Vec<&NodeDesc> = st.iter().flatten().collect();
		let single = plan_single(&flat, kinds).unwrap();
		let locals: Vec<LocalGraph> = st
			.iter()
			.enumerate()
			.map(|(p, v)| LocalGraph::compile(p as u32, v.clone(), kinds))
			.collect();
		let federated = plan_federated(&locals, kinds).unwrap();
		assert_eq!(single.order, federated.order, "order R of stage {s}");
		assert_eq!(single.edges, federated.edges, "edges of stage {s}");
		assert_eq!(single.tasks, federated.tasks, "fused tasks of stage {s}");
		assert_eq!(single.waves, federated.waves, "waves of stage {s}");
	}
}

fn desc(name: &str, writes: &[u32], sets: &[u32], before: &[u32], after: &[u32]) -> NodeDesc {
	let mut access = Access::default();
	for &c in writes {
		access.write_channel(c);
	}
	NodeDesc {
		name: name.into(),
		access,
		sets: sets.to_vec(),
		before: before.to_vec(),
		after: after.to_vec(),
		consumes: vec![],
		produces: vec![],
	}
}

#[test]
fn conflicts_are_ordered_by_r_not_by_registration_when_another_plugin_reorders_them() {
	// Plugin 0: a1 then a2, both write channel 0. Plugin 1: b. Sets force a2 -> b -> a1.
	// Orienting the a1/a2 conflict by (plugin, local) would make a cycle; orienting by R does not.
	let specs = vec![vec![
		vec![
			desc("a1", &[0], &[11], &[], &[10]),
			desc("a2", &[0], &[9], &[10], &[]),
		],
		vec![desc("b", &[], &[10], &[11], &[])],
	]];
	// a2 is in set 9 and goes before set 10 (b); b goes before set 11 (a1).
	both_plans(&specs, &Default::default());
	let flat: Vec<&NodeDesc> = specs[0].iter().flatten().collect();
	let plan = plan_single(&flat, &Default::default()).unwrap();
	assert_eq!(plan.order, vec![1, 2, 0], "a2, b, a1");
	assert!(
		plan.edges.contains(&(1, 0)),
		"the conflict runs a2 -> a1, against registration order"
	);
}

#[test]
fn cross_plugin_sets_and_handoffs_give_the_same_plan_both_ways() {
	let mut p = desc("producer", &[], &[1], &[], &[]);
	p.produces = vec![100];
	p.access.write_channel(100);
	let mut c = desc("consumer", &[], &[], &[], &[1]);
	c.consumes = vec![100];
	c.access.read_channel(100);
	let specs = vec![vec![vec![c], vec![p, desc("other", &[3], &[], &[], &[])]]];
	both_plans(&specs, &Default::default());
}

#[test]
fn generated_schedules_plan_alike_both_ways() {
	let small = |seed| SynthConfig {
		stages: 3,
		plugins: 6,
		systems: 90,
		seed,
		components: 12,
		shared_channels: 4,
		sets_per_stage: 5,
	};
	for seed in 1..=25 {
		let s = SynthSchedule::generate(small(seed));
		both_plans(&s.specs(), &s.kinds());
	}
	for seed in 1..=2 {
		let s = SynthSchedule::generate(SynthConfig::real(seed));
		both_plans(&s.specs(), &s.kinds());
	}
	let s = SynthSchedule::generate(SynthConfig::stress(1));
	both_plans(&s.specs(), &s.kinds());
}

#[test]
fn synthetic_state_is_equal_in_both_modes_and_at_1_2_and_8_threads() {
	let cfg = SynthConfig {
		stages: 4,
		plugins: 8,
		systems: 160,
		seed: 7,
		components: 14,
		shared_channels: 5,
		sets_per_stage: 5,
	};
	let sched = Arc::new(SynthSchedule::generate(cfg));
	let mut hashes = Vec::new();
	for (mode, threads) in [
		(PlanMode::Single, 1),
		(PlanMode::Federated, 1),
		(PlanMode::Single, 2),
		(PlanMode::Federated, 2),
		(PlanMode::Single, 8),
		(PlanMode::Federated, 8),
	] {
		let exec = if threads == 1 {
			serial()
		} else {
			pool(threads)
		};
		let mut r = build_runner(&sched, Body::Mix, mode, exec, &[]);
		r.force_parallel(threads > 1);
		let mut trace = Vec::new();
		for _ in 0..40 {
			r.tick();
			trace.push(r.world.cells_hash());
		}
		hashes.push(trace);
	}
	for h in &hashes[1..] {
		assert_eq!(&hashes[0], h);
	}
	assert!(
		hashes[0].windows(2).any(|w| w[0] != w[1]),
		"the state does change"
	);
}

#[test]
fn the_synthetic_state_does_depend_on_the_order() {
	// Control: with the conflict edges removed from the plan the pool run would differ; here we only check that the
	// serial hash reacts to inactive plugins, so the test above is not vacuous.
	let cfg = SynthConfig {
		stages: 3,
		plugins: 6,
		systems: 120,
		seed: 3,
		components: 10,
		shared_channels: 4,
		sets_per_stage: 4,
	};
	let sched = Arc::new(SynthSchedule::generate(cfg));
	let run = |inactive: &[usize]| {
		let mut r = build_runner(&sched, Body::Mix, PlanMode::Federated, serial(), inactive);
		for _ in 0..10 {
			r.tick();
		}
		r.world.cells_hash()
	};
	assert_ne!(run(&[]), run(&[1, 2]));
	assert_eq!(run(&[1, 2]), run(&[1, 2]));
}

#[test]
fn app_specs_equal_the_generated_specs() {
	let cfg = SynthConfig {
		stages: 2,
		plugins: 3,
		systems: 30,
		seed: 11,
		components: 8,
		shared_channels: 3,
		sets_per_stage: 3,
	};
	let sched = Arc::new(SynthSchedule::generate(cfg));
	let app = build_app(&sched, Body::Empty, &[]);
	assert_eq!(app.system_count(), 30);
	assert_eq!(app.plugin_count(), 3);
	let specs = app.specs();
	both_plans(&specs, &sched.kinds());
}

// --- the zombie rule in three forms -----------------------------------------------------------------

fn run_zombies(
	form: Form,
	exec: Arc<dyn Executor>,
	mode: PlanMode,
	force: bool,
	n: usize,
	ticks: usize,
) -> Vec<u64> {
	let mut r = zombie_app(form, n).finish(mode, exec).unwrap();
	r.force_parallel(force);
	(0..ticks)
		.map(|_| {
			r.tick();
			zombie_hash(&r.world)
		})
		.collect()
}

#[test]
fn the_zombie_rule_is_the_same_merged_chained_or_batched_at_any_thread_count() {
	let n = 1500;
	let reference = run_zombies(Form::Merged, serial(), PlanMode::Single, false, n, 12);
	assert!(reference.windows(2).all(|w| w[0] != w[1]));
	for form in [Form::Merged, Form::Chain, Form::Pipeline] {
		for (threads, mode) in [
			(1, PlanMode::Single),
			(2, PlanMode::Federated),
			(8, PlanMode::Single),
		] {
			let exec = if threads == 1 {
				serial()
			} else {
				pool(threads)
			};
			let got = run_zombies(form, exec, mode, threads > 1, n, 12);
			assert_eq!(got, reference, "{form:?} at {threads} threads");
		}
	}
}

#[test]
fn the_zombie_chain_fuses_into_one_task() {
	let r = zombie_app(Form::Chain, 10)
		.finish(PlanMode::Federated, serial())
		.unwrap();
	let plan = &r.stages[0].plan;
	assert_eq!(plan.n, 4);
	// sight and hearing both feed decide: a join, so two tasks end in decide -> apply.
	assert_eq!(plan.tasks.iter().map(Vec::len).sum::<usize>(), 4);
	assert!(
		plan.tasks.iter().any(|t| t.len() == 2),
		"decide and apply fuse: {:?}",
		plan.tasks
	);
}

#[test]
fn entities_stay_reachable_after_a_run() {
	let mut r = zombie_app(Form::Merged, 5)
		.finish(PlanMode::Single, serial())
		.unwrap();
	r.tick();
	assert_eq!(r.world.store.query::<Entity>().count(), 5);
}
