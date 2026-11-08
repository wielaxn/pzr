//! Partial Rust port of the author's own engine (C++).
//!
//! `skip_if_empty` and `Filled`: a consumer of empty handoffs does not run, the skip cascades along a chain, and every way
//! of running the plan gives the same state.

use pz_entities::{
	App, Executor, Filled, Handoff, In, Local, Out, PlanError, Plugin, PluginCtx, ResMut, Runner,
	StageId,
};

const STAGE: StageId = StageId(0);
const TICKS: usize = 18;

#[derive(Default)]
struct Counters {
	doubled: u32,
	summed: u32,
	either: u32,
	exclusive: u32,
	plain: u32,
	watched: u32,
	total: u64,
}

/// A handoff that says when it is empty.
#[derive(Default)]
struct Doubled(Vec<u64>);

impl Handoff for Doubled {
	fn clear(&mut self) {
		self.0.clear();
	}

	fn is_empty(&self) -> bool {
		self.0.is_empty()
	}
}

/// A handoff that keeps the default `is_empty`: it is never known to be empty.
#[derive(Default)]
struct Plain(Vec<u32>);

impl Handoff for Plain {
	fn clear(&mut self) {
		self.0.clear();
	}
}

/// Numbers on every third tick.
fn produce_threes(
	mut tick: Local<u32>,
	mut out: Out<Vec<u32>>,
) {
	*tick += 1;
	if (*tick).is_multiple_of(3) {
		out.extend([1, 2, 3]);
	}
}

/// Bytes on every second tick.
fn produce_twos(
	mut tick: Local<u32>,
	mut out: Out<Vec<u8>>,
) {
	*tick += 1;
	if (*tick).is_multiple_of(2) {
		out.push(9);
	}
}

fn double(
	numbers: In<Vec<u32>>,
	mut counters: ResMut<Counters>,
) -> Doubled {
	counters.doubled += 1;
	Doubled(numbers.iter().map(|n| u64::from(*n) * 2).collect())
}

fn sum_doubled(
	doubled: In<Doubled>,
	mut counters: ResMut<Counters>,
) {
	counters.summed += 1;
	counters.total += doubled.0.iter().sum::<u64>();
}

fn either_input(
	_threes: In<Vec<u32>>,
	_twos: In<Vec<u8>>,
	mut counters: ResMut<Counters>,
) {
	counters.either += 1;
}

fn plain_empty() -> Plain {
	Plain(Vec::new())
}

fn plain_consumer(
	_plain: In<Plain>,
	mut counters: ResMut<Counters>,
) {
	counters.plain += 1;
}

fn watch(
	threes: Filled<Vec<u32>>,
	mut counters: ResMut<Counters>,
) {
	counters.watched += u32::from(threes.any());
}

struct Setup;

impl Plugin for Setup {
	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		ctx.add_system(STAGE, produce_threes);
		ctx.add_system(STAGE, produce_twos);
		ctx.add_system(STAGE, double).skip_if_empty();
		ctx.add_system(STAGE, sum_doubled).skip_if_empty();
		ctx.add_system(STAGE, either_input).skip_if_empty();
		ctx.add_system(STAGE, plain_empty);
		ctx.add_system(STAGE, plain_consumer).skip_if_empty();
		ctx.add_system(STAGE, watch);
		ctx.add_exclusive(STAGE, |_world, resources| {
			resources.write::<Counters>().expect("counters").exclusive += 1;
		})
		.named("exclusive_consumer")
		.takes::<Vec<u32>>()
		.skip_if_empty();
	}
}

fn runner() -> Runner {
	let mut app = App::new(&[STAGE]);
	app.resources.insert(Counters::default());
	app.add_plugin(Setup);
	app.finish().expect("the plan")
}

/// (doubled runs, summed runs, either runs, exclusive runs, plain runs, watched ticks, total)
fn outcome(runner: &Runner) -> (u32, u32, u32, u32, u32, u32, u64) {
	let c = runner.resources.read::<Counters>().expect("counters");
	(c.doubled, c.summed, c.either, c.exclusive, c.plain, c.watched, c.total)
}

#[test]
fn a_consumer_of_empty_handoffs_is_skipped_and_the_skip_cascades() {
	let mut runner = runner();
	for _ in 0..TICKS {
		runner.tick();
	}
	// numbers on 6 of 18 ticks; the doubled list follows them; either input: ticks divisible by 2 or 3 (12 of 18)
	// a handoff that never says it is empty keeps its consumer running on every tick
	assert_eq!(outcome(&runner), (6, 6, 12, 6, 18, 6, 6 * 12));
}

#[test]
fn every_way_of_running_gives_the_same_state() {
	let mut serial = runner();
	for _ in 0..TICKS {
		serial.tick();
	}
	let expected = outcome(&serial);
	let mut waves = runner();
	for _ in 0..TICKS {
		waves.tick_by_waves();
	}
	assert_eq!(outcome(&waves), expected);
	for (executor, fuse) in
		[(Executor::Pool, true), (Executor::Pool, false), (Executor::Auto, true)]
	{
		let mut other = runner();
		other.set_executor(executor);
		other.set_threads(4);
		other.set_fusion(fuse);
		for _ in 0..TICKS {
			other.tick();
		}
		assert_eq!(outcome(&other), expected, "{executor:?} fuse {fuse}");
	}
}

#[test]
fn a_skipped_system_is_not_counted_as_a_run() {
	let mut runner = runner();
	for _ in 0..TICKS {
		runner.tick();
	}
	let doubled = runner.handoff_stats_of::<Doubled>().expect("the doubled handoff");
	assert_eq!(doubled.produced, 6);
	assert_eq!(doubled.taken_fused + doubled.taken_split, 6);
}

#[test]
fn skip_if_empty_on_a_system_that_takes_nothing_is_a_plan_error() {
	fn lonely(mut counters: ResMut<Counters>) {
		counters.plain += 1;
	}
	struct Lonely;
	impl Plugin for Lonely {
		fn build(
			&self,
			ctx: &mut PluginCtx<'_>,
		) {
			ctx.add_system(STAGE, lonely).skip_if_empty();
		}
	}
	let mut app = App::new(&[STAGE]);
	app.resources.insert(Counters::default());
	app.add_plugin(Lonely);
	assert!(matches!(
		app.finish().err().expect("nothing to be empty"),
		PlanError::SkipWithoutInput { system } if system == "lonely::lonely"
	));
}

#[test]
fn a_run_condition_still_switches_a_skippable_system_off() {
	fn make(condition_holds: bool) -> Runner {
		struct Gated(bool);
		impl Plugin for Gated {
			fn build(
				&self,
				ctx: &mut PluginCtx<'_>,
			) {
				let holds = self.0;
				ctx.add_system(STAGE, produce_threes);
				ctx.add_system(STAGE, double).skip_if_empty().run_if(move |_| holds);
			}
		}
		let mut app = App::new(&[STAGE]);
		app.resources.insert(Counters::default());
		app.add_plugin(Gated(condition_holds));
		app.finish().expect("the plan")
	}
	for (holds, runs) in [(true, 6), (false, 0)] {
		let mut runner = make(holds);
		for _ in 0..TICKS {
			runner.tick();
		}
		assert_eq!(runner.resources.read::<Counters>().expect("counters").doubled, runs);
	}
}
