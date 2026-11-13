//! The routes asked for in one tick are searched as one batch, and the answers do not depend on how the batch was searched: one thread,
//! or two, or eight, in the scheduler's systems or straight on the service (spec `spec/sim/navigation.md` N2 and N15; ecs.md 32).

use pz_entities::Runner;
use pz_entities::hecs::Entity;
use pz_nav::ecs::resources::search_workers::SearchWorkers;
use pz_nav::{
	Actor, PathAnswer, PathAsk, PathRequest, PathService, PathTicket, SearchPolicy, Searcher,
};
use pz_world::{SquarePos, Terrain};

mod support;
use support::{AskedRoutes, ground_with_crates, nav_app};

const GROUND_SIDE_SQUARES: i32 = 40;
const BATCH_SIZES: [usize; 4] = [1, 8, 64, 256];
const WORKER_COUNTS: [usize; 3] = [1, 2, 8];
/// Ticks until the last answer of the largest batch has been handed back (four a tick after the first eight).
const TICKS_TO_ANSWER_ALL: usize = 80;

/// Crates in columns with gaps that alternate ends, so most routes wind and some squares are blocked.
fn walled(
	x: i32,
	y: i32,
) -> bool {
	x % 6 == 3
		&& if (x / 6) % 2 == 0 {
			y < GROUND_SIDE_SQUARES - 4
		} else {
			y >= 4
		}
}

fn runner() -> Runner {
	nav_app(ground_with_crates(GROUND_SIDE_SQUARES, walled))
}

/// Squares from a fixed arithmetic sequence: the same for every run, spread over the ground, some of them blocked by a crate.
fn square_for(number: u64) -> SquarePos {
	let mixed =
		number.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407)
			>> 33;
	let side = GROUND_SIDE_SQUARES as u64;
	SquarePos::new((mixed % side) as i32, ((mixed / side) % side) as i32, 0)
}

fn requests(count: usize) -> Vec<PathRequest> {
	(0..count as u64)
		.map(|index| PathRequest {
			actor: if index % 5 == 0 {
				Actor::Player
			} else {
				Actor::Zombie
			},
			start: square_for(index * 2),
			goal: square_for(index * 2 + 1),
		})
		.collect()
}

fn asks(count: usize) -> Vec<PathAsk> {
	let asker = Entity::DANGLING;
	requests(count)
		.into_iter()
		.map(|request| PathAsk {
			character: asker,
			actor: request.actor,
			start: request.start,
			goal: request.goal,
		})
		.collect()
}

/// Everything a run of the scheduler gives back for a batch asked in its first tick: the answers by ticket and the order they were
/// handed back in.
struct Delivered {
	answers: Vec<Option<PathAnswer>>,
	order: Vec<PathTicket>,
}

fn run_batch(
	count: usize,
	policy: SearchPolicy,
) -> Delivered {
	let mut runner = runner();
	runner.resources.write::<PathService>().expect("service").set_search_policy(policy);
	let asker = runner.world.spawn(());
	let mut batch = asks(count);
	batch.iter_mut().for_each(|ask| ask.character = asker);
	runner.resources.write::<AskedRoutes>().expect("asked routes").0 = batch;
	let mut order = Vec::new();
	for _ in 0..TICKS_TO_ANSWER_ALL {
		runner.tick();
		let mut service = runner.resources.write::<PathService>().expect("service");
		order.extend(service.take_answered().into_iter().map(|answered| answered.ticket));
	}
	let mut service = runner.resources.write::<PathService>().expect("service");
	let answers =
		(0..count as u64).map(|n| service.take_answer(PathTicket::from_number(n))).collect();
	Delivered {
		answers,
		order,
	}
}

#[test]
fn a_batch_gives_the_same_answers_on_one_two_and_eight_workers() {
	for count in BATCH_SIZES {
		let serial = run_batch(count, SearchPolicy::serial());
		assert_eq!(serial.order.len(), count, "every answer is handed back ({count} requests)");
		assert!(serial.answers.iter().all(Option::is_some));
		for workers in WORKER_COUNTS {
			let policy = SearchPolicy {
				workers,
				parallel_from: 1,
			};
			let parallel = run_batch(count, policy);
			assert_eq!(parallel.order, serial.order, "{count} requests, {workers} workers");
			assert_eq!(parallel.answers, serial.answers, "{count} requests, {workers} workers");
		}
	}
}

#[test]
fn the_batch_has_routes_and_failures_in_it() {
	let delivered = run_batch(256, SearchPolicy::serial());
	let found = |answer: &Option<PathAnswer>| matches!(answer, Some(PathAnswer::Found(_)));
	let failed = |answer: &Option<PathAnswer>| matches!(answer, Some(PathAnswer::Failed));
	assert!(
		delivered.answers.iter().any(found),
		"no route was found: the test world is too blocked"
	);
	assert!(delivered.answers.iter().any(failed), "no request failed: the test world is too open");
}

#[test]
fn the_workers_answer_in_the_order_given_and_as_a_lone_searcher_does() {
	let world = ground_with_crates(GROUND_SIDE_SQUARES, walled);
	let batch = requests(100);
	let mut alone = Searcher::new();
	let expected: Vec<PathAnswer> =
		batch.iter().map(|request| alone.search(&world, request)).collect();
	for workers in WORKER_COUNTS.into_iter().filter(|workers| *workers > 1) {
		let mut pool = SearchWorkers::default();
		pool.set_policy(SearchPolicy {
			workers,
			parallel_from: 1,
		});
		for round in 0..2 {
			let answers =
				pool.search(&world, &batch).expect("a batch this size is searched side by side");
			assert_eq!(
				answers, expected,
				"{workers} workers, round {round} (the second uses warm caches)"
			);
		}
	}
}

#[test]
fn a_batch_smaller_than_the_threshold_is_left_to_the_caller() {
	let world = ground_with_crates(GROUND_SIDE_SQUARES, walled);
	let mut pool = SearchWorkers::default();
	pool.set_policy(SearchPolicy {
		workers: 4,
		parallel_from: 10,
	});
	assert!(pool.search(&world, &requests(9)).is_none());
	assert!(pool.search(&world, &requests(10)).is_some());
	pool.set_policy(SearchPolicy::serial());
	assert!(pool.search(&world, &requests(100)).is_none());
}

#[test]
fn the_tickets_of_a_batch_are_numbered_before_a_later_request_gets_one() {
	let mut runner = runner();
	let asker = runner.world.spawn(());
	let mut batch = asks(3);
	batch.iter_mut().for_each(|ask| ask.character = asker);
	runner.resources.write::<AskedRoutes>().expect("asked routes").0 = batch;
	runner.tick();
	let service = runner.resources.read::<PathService>().expect("service");
	assert_eq!(service.in_flight(), 3);
	drop(service);
	let terrain = runner.resources.read::<Terrain>().expect("terrain");
	let mut service = runner.resources.write::<PathService>().expect("service");
	let next =
		service.request(&*terrain.view(), 1, asker, Actor::Zombie, square_for(1), square_for(2));
	assert_eq!(next.number(), 3, "the tickets of a batch come first, in the order asked");
}
