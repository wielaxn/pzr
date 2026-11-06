//! Behaviour of the tick loop on invented data: phase order, boundaries, hooks and determinism.

use std::cell::RefCell;
use std::rc::Rc;
use std::thread;

use pz_core::{GameTime, Tick, WorldRng};
use pz_entities::{Entity, EntityKind, Handle, WorkerMarks, ZombieKind};
use pz_sim::{HookPoint, PHASE_COUNT, Phase, SimMode, World, WorldConfig};

#[derive(Clone, Copy, Debug, PartialEq)]
struct Position {
	x: f32,
	y: f32,
}

const MODES: [SimMode; 3] = [SimMode::Server, SimMode::Client, SimMode::Solo];

fn new_world(seed: u64) -> World {
	new_world_in(SimMode::Server, seed)
}

fn new_world_in(mode: SimMode, seed: u64) -> World {
	World::new(WorldConfig {
		mode,
		seed,
		start_time: GameTime::default(),
	})
}

fn shared<T>(value: T) -> Rc<RefCell<T>> {
	Rc::new(RefCell::new(value))
}

#[test]
fn a_new_world_starts_at_tick_zero_with_its_seed_and_clock() {
	let world = World::new(WorldConfig {
		mode: SimMode::Server,
		seed: 77,
		start_time: GameTime::from_hours(9.0).unwrap(),
	});

	assert_eq!(world.tick(), Tick(0));
	assert_eq!(world.seed(), 77);
	assert_eq!(world.game_time().hours(), 9.0);
	assert!(world.entities().is_empty());
}

#[test]
fn a_tick_runs_every_phase_once_in_the_declared_order_between_the_tick_hooks() {
	let mut world = new_world(1);
	let log = shared(Vec::new());
	let points = std::iter::once(HookPoint::TickStart)
		.chain(Phase::ALL.map(HookPoint::AfterPhase))
		.chain(std::iter::once(HookPoint::TickEnd));
	for point in points {
		let log = Rc::clone(&log);
		world.on(point, Box::new(move |_| log.borrow_mut().push(point)));
	}

	world.step();

	let expected: Vec<HookPoint> = std::iter::once(HookPoint::TickStart)
		.chain(Phase::ALL.map(HookPoint::AfterPhase))
		.chain(std::iter::once(HookPoint::TickEnd))
		.collect();
	assert_eq!(*log.borrow(), expected);
	assert_eq!(Phase::ALL.len(), PHASE_COUNT);
}

#[test]
fn stepping_counts_ticks_and_hooks_see_the_tick_they_run_in() {
	let mut world = new_world(1);
	let seen = shared(Vec::new());
	let seen_in_hook = Rc::clone(&seen);
	world.on(
		HookPoint::TickStart,
		Box::new(move |ctx| seen_in_hook.borrow_mut().push(ctx.tick)),
	);

	world.run_ticks(3);
	assert_eq!(world.tick(), Tick(3));
	world.run_until(Tick(5));
	assert_eq!(world.tick(), Tick(5));
	world.run_until(Tick(2));
	assert_eq!(world.tick(), Tick(5));

	assert_eq!(
		*seen.borrow(),
		vec![Tick(0), Tick(1), Tick(2), Tick(3), Tick(4)]
	);
}

#[test]
fn hooks_at_one_point_run_in_registration_order() {
	let mut world = new_world(1);
	let log = shared(Vec::new());
	for name in ["first", "second", "third"] {
		let log = Rc::clone(&log);
		world.on(
			HookPoint::TickEnd,
			Box::new(move |_| log.borrow_mut().push(name)),
		);
	}

	world.step();

	assert_eq!(*log.borrow(), vec!["first", "second", "third"]);
}

#[test]
fn a_spawn_recorded_by_a_hook_appears_at_the_boundary_not_before() {
	let mut world = new_world(1);
	let seen = shared(Vec::new());
	let at_start = Rc::clone(&seen);
	world.on(
		HookPoint::TickStart,
		Box::new(move |ctx| {
			ctx.commands
				.spawn::<ZombieKind, _>((Position { x: 1.0, y: 2.0 },));
			at_start
				.borrow_mut()
				.push(("start, after recording", ctx.entities.len()));
		}),
	);
	let after_climate = Rc::clone(&seen);
	world.on(
		HookPoint::AfterPhase(Phase::Climate),
		Box::new(move |ctx| {
			after_climate
				.borrow_mut()
				.push(("after climate", ctx.entities.len()))
		}),
	);

	world.step();

	assert_eq!(
		*seen.borrow(),
		vec![("start, after recording", 0), ("after climate", 1)]
	);
	assert_eq!(world.entities().len(), 1);
}

#[test]
fn worker_streams_differ_by_tick_and_by_hook_point_and_repeat_for_the_same_seed() {
	fn first_draws(seed: u64) -> Vec<(HookPoint, Tick, u64)> {
		let mut world = new_world(seed);
		let draws = shared(Vec::new());
		for point in [HookPoint::TickStart, HookPoint::AfterPhase(Phase::Zombies)] {
			let draws = Rc::clone(&draws);
			world.on(
				point,
				Box::new(move |ctx| {
					let draw = ctx.worker_rng(5).next_u64();
					draws.borrow_mut().push((point, ctx.tick, draw));
				}),
			);
		}
		world.run_ticks(2);
		draws.take()
	}

	let run = first_draws(9);
	assert_eq!(run, first_draws(9));
	let values: Vec<u64> = run.iter().map(|(_, _, draw)| *draw).collect();
	let mut distinct = values.clone();
	distinct.sort_unstable();
	distinct.dedup();
	assert_eq!(distinct.len(), values.len(), "{run:?}");
	assert_ne!(run[0].2, first_draws(10)[0].2);
}

/// A small world for the determinism tests. At the start of each tick one zombie appears at a random place
/// drawn from the world stream; after the zombies phase every zombie takes a random step in parallel (four
/// threads, each entity using its own stream), and moved zombies are marked dirty through per-worker lists.
fn world_with_wandering_zombies(seed: u64) -> World {
	wandering_zombies_in(SimMode::Server, seed)
}

fn wandering_zombies_in(mode: SimMode, seed: u64) -> World {
	const WORKERS: usize = 4;
	let mut world = new_world_in(mode, seed);
	world.on(
		HookPoint::TickStart,
		Box::new(|ctx| {
			let position = Position {
				x: ctx.rng.unit_f64() as f32 * 100.0,
				y: ctx.rng.unit_f64() as f32 * 100.0,
			};
			ctx.commands.spawn::<ZombieKind, _>((position,));
		}),
	);
	world.on(
		HookPoint::AfterPhase(Phase::Zombies),
		Box::new(|ctx| {
			let mut work: Vec<Wanderer> = ctx
				.entities
				.query::<(Entity, &Position)>()
				.iter()
				.map(|(id, position)| Wanderer {
					handle: ctx.entities.handle_of(id).unwrap(),
					position: *position,
					rng: ctx.worker_rng(u64::from(id.id())),
				})
				.collect();
			// Storage order is not part of the contract, so split the work by a fixed rule: sorted by id.
			work.sort_by_key(|wanderer| wanderer.handle.to_raw().0);
			let chunk_size = work.len().div_ceil(WORKERS).max(1);
			let mut marks: Vec<WorkerMarks> = (0..WORKERS).map(|_| WorkerMarks::new()).collect();
			thread::scope(|scope| {
				for (chunk, worker_marks) in work.chunks_mut(chunk_size).zip(marks.iter_mut()) {
					scope.spawn(move || step_chunk(chunk, worker_marks));
				}
			});
			for wanderer in &work {
				*ctx.entities
					.get_mut_by_handle::<Position>(wanderer.handle)
					.unwrap() = wanderer.position;
			}
			ctx.dirty.merge_worker_marks(&mut marks);
		}),
	);
	world
}

struct Wanderer {
	handle: Handle,
	position: Position,
	rng: WorldRng,
}

fn step_chunk(chunk: &mut [Wanderer], marks: &mut WorkerMarks) {
	for wanderer in chunk {
		wanderer.position.x += wanderer.rng.unit_f64() as f32 - 0.5;
		wanderer.position.y += wanderer.rng.unit_f64() as f32 - 0.5;
		marks.mark(wanderer.handle);
	}
}

/// Everything observable about the world, in an order that does not depend on storage layout.
fn fingerprint(world: &mut World) -> (u64, Vec<(u64, u32, u32)>, Vec<u64>) {
	let mut zombies: Vec<(u64, u32, u32)> = world
		.entities()
		.query::<(Entity, &Position)>()
		.iter()
		.map(|(id, p)| (pz_entities::id_to_raw(id), p.x.to_bits(), p.y.to_bits()))
		.collect();
	zombies.sort_unstable();
	let dirty = world
		.take_dirty(EntityKind::Zombie)
		.into_iter()
		.map(|handle| handle.to_raw().0)
		.collect();
	(world.tick().0, zombies, dirty)
}

#[test]
fn the_same_seed_gives_the_same_world_after_the_same_number_of_ticks() {
	let mut first = world_with_wandering_zombies(2024);
	let mut second = world_with_wandering_zombies(2024);
	first.run_ticks(60);
	second.run_ticks(60);

	let (tick, zombies, dirty) = fingerprint(&mut first);
	assert_eq!(tick, 60);
	assert_eq!(zombies.len(), 60);
	assert_eq!(dirty.len(), 60);
	assert_eq!((tick, zombies, dirty), fingerprint(&mut second));
}

#[test]
fn stopping_and_continuing_gives_the_same_world_as_one_long_run() {
	let mut whole = world_with_wandering_zombies(5);
	let mut parts = world_with_wandering_zombies(5);
	whole.run_ticks(40);
	parts.run_ticks(15);
	parts.run_until(Tick(40));

	assert_eq!(fingerprint(&mut whole).1, fingerprint(&mut parts).1);
}

#[test]
fn a_different_seed_gives_a_different_world() {
	let mut a = world_with_wandering_zombies(1);
	let mut b = world_with_wandering_zombies(2);
	a.run_ticks(10);
	b.run_ticks(10);

	assert_ne!(fingerprint(&mut a).1, fingerprint(&mut b).1);
}

#[test]
fn each_mode_has_its_tick_rate() {
	assert_eq!(SimMode::Server.tick_rate().per_second(), 10);
	assert_eq!(SimMode::Client.tick_rate().per_second(), 60);
	assert_eq!(SimMode::Solo.tick_rate().per_second(), 60);
	for mode in MODES {
		assert_eq!(new_world_in(mode, 1).tick_rate(), mode.tick_rate());
	}
}

const STOCK_START_HOUR: f64 = 9.0;
/// The time of day is a 32-bit float (calendar-climate K2): at 09:00 one tick of a 60 per second client adds a few thousandths of a game second of error.
const CLOCK_ROUNDING_SECONDS: f64 = 0.1;

#[test]
fn one_simulated_second_is_one_rate_of_ticks_and_the_same_game_time_in_every_mode() {
	const GAME_SECONDS_PER_WALL_SECOND: f64 = 16.0;
	for mode in MODES {
		let mut world = new_world_in(mode, 1);
		// the stock start hour: a clock at exactly 07:00 counts a night at its first update, which moves the world age a day
		world.set_clock_time(0, STOCK_START_HOUR);
		let hours_before = world.game_time().hours();

		world.run_seconds(1.0).unwrap();

		assert_eq!(world.tick(), Tick(u64::from(mode.tick_rate().per_second())));
		let game_seconds = (world.game_time().hours() - hours_before) * 3600.0;
		assert!(
			(game_seconds - GAME_SECONDS_PER_WALL_SECOND).abs() < CLOCK_ROUNDING_SECONDS,
			"{mode:?}: {game_seconds}"
		);
	}
}

#[test]
fn hooks_see_the_rate_of_their_world() {
	for mode in MODES {
		let mut world = new_world_in(mode, 1);
		let seen = shared(None);
		let seen_in_hook = Rc::clone(&seen);
		world.on(
			HookPoint::TickStart,
			Box::new(move |ctx| *seen_in_hook.borrow_mut() = Some(ctx.tick_rate)),
		);

		world.step();

		assert_eq!(*seen.borrow(), Some(mode.tick_rate()));
	}
}

#[test]
fn a_negative_run_length_is_rejected() {
	let mut world = new_world(1);
	assert!(world.run_seconds(-1.0).is_err());
	assert_eq!(world.tick(), Tick(0));
}

#[test]
fn worker_streams_still_differ_by_tick_in_every_mode() {
	for mode in MODES {
		let mut world = new_world_in(mode, 3);
		let draws = shared(Vec::new());
		let draws_in_hook = Rc::clone(&draws);
		world.on(
			HookPoint::TickStart,
			Box::new(move |ctx| {
				draws_in_hook
					.borrow_mut()
					.push(ctx.worker_rng(1).next_u64())
			}),
		);

		world.run_ticks(4);

		let mut distinct = draws.take();
		distinct.sort_unstable();
		distinct.dedup();
		assert_eq!(distinct.len(), 4, "{mode:?}");
	}
}

#[test]
fn every_mode_is_deterministic_and_resumable() {
	for mode in MODES {
		let mut first = wandering_zombies_in(mode, 2024);
		let mut second = wandering_zombies_in(mode, 2024);
		let mut resumed = wandering_zombies_in(mode, 2024);
		first.run_ticks(40);
		second.run_ticks(40);
		resumed.run_ticks(15);
		resumed.run_until(Tick(40));

		let expected = fingerprint(&mut first);
		assert_eq!(expected, fingerprint(&mut second), "{mode:?}");
		assert_eq!(expected.1, fingerprint(&mut resumed).1, "{mode:?}");
	}
}
