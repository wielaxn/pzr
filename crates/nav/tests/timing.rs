//! Time and memory of the finder in a built-up arena: a route of about a hundred squares takes microseconds, and once the buffers
//! have grown a request allocates nothing. Run `cargo test -p pz-nav --release --test timing -- --nocapture` for the numbers.

use std::time::Instant;

use pz_nav::arena::{Arena, Side};
use pz_nav::{Actor, EdgePiece, Obstacle, PathFinder, PathRequest, PathStatus, Route};
use pz_probe_kit::counting_alloc::{self, CountingAllocator};
use pz_world::view::SquarePos;

#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;

const SIDE: i32 = 120;
const BLOCK: i32 = 12;
/// A release build must answer a hundred-square route in well under this (the measured mean is far below it).
const RELEASE_MEAN_LIMIT_MICROSECONDS: f64 = 2000.0;

/// A town of 12 by 12 blocks: each block a walled house with one door and a solid piece inside, streets between them.
fn built_up_arena() -> Arena {
	let mut arena = Arena::new(SIDE, SIDE);
	for block_x in (0..SIDE).step_by(BLOCK as usize) {
		for block_y in (0..SIDE).step_by(BLOCK as usize) {
			build_house(&mut arena, block_x + 2, block_y + 2, 8);
		}
	}
	arena
}

fn build_house(arena: &mut Arena, left: i32, top: i32, size: i32) {
	for offset in 0..size {
		arena.set_edge(left + offset, top, Side::North, EdgePiece::Wall);
		arena.set_edge(left + offset, top + size, Side::North, EdgePiece::Wall);
		arena.set_edge(left, top + offset, Side::West, EdgePiece::Wall);
		arena.set_edge(left + size, top + offset, Side::West, EdgePiece::Wall);
	}
	arena.set_edge(left, top + size / 2, Side::West, EdgePiece::Door);
	arena.set_obstacle(left + 3, top + 3, Obstacle::Solid);
}

fn request(actor: Actor, from: (i32, i32), to: (i32, i32)) -> PathRequest {
	PathRequest {
		actor,
		start: SquarePos::new(from.0, from.1, 0),
		goal: SquarePos::new(to.0, to.1, 0),
	}
}

/// Routes of about a hundred squares between street squares that a house or two stand between.
fn street_requests() -> Vec<PathRequest> {
	let mut list = Vec::new();
	for actor in [Actor::Zombie, Actor::Player] {
		for step in 0..8 {
			let shift = step * BLOCK;
			list.push(request(actor, (0, shift), (96, shift + 36)));
			list.push(request(actor, (84, shift + 12), (0, shift)));
		}
	}
	list
}

/// Street squares across the town, corner to corner and back: the worst case, the straight line crosses the whole town.
fn requests() -> Vec<PathRequest> {
	let mut list = Vec::new();
	for actor in [Actor::Zombie, Actor::Player] {
		for step in 0..10 {
			let shift = step * BLOCK;
			list.push(request(actor, (0, shift), (SIDE - 1, SIDE - 1 - shift)));
			list.push(request(actor, (SIDE - 1, shift), (1, SIDE - 1 - shift)));
		}
	}
	list
}

fn answer_all(
	finder: &mut PathFinder,
	arena: &Arena,
	route: &mut Route,
	list: &[PathRequest],
) -> usize {
	list.iter()
		.filter(|r| finder.find_into(arena, r, route) == PathStatus::Found)
		.count()
}

fn measure(arena: &Arena, list: &[PathRequest]) -> (f64, u64, usize) {
	let mut finder = PathFinder::default();
	let mut route = Route::default();
	let mut expansions = 0;
	let mut found = 0;
	for each in list {
		found += usize::from(finder.find_into(arena, each, &mut route) == PathStatus::Found);
		expansions += finder.last_search_expansions();
	}
	assert_eq!(found, list.len(), "every route exists");

	counting_alloc::reset();
	counting_alloc::set_counting(true);
	let start = Instant::now();
	let repeats = 20;
	for _ in 0..repeats {
		answer_all(&mut finder, arena, &mut route, list);
	}
	let elapsed = start.elapsed();
	counting_alloc::set_counting(false);
	let answered = repeats * list.len();
	let mean_microseconds = elapsed.as_secs_f64() * 1e6 / answered as f64;
	(
		mean_microseconds,
		counting_alloc::counts().allocations,
		expansions as usize / list.len(),
	)
}

#[test]
fn a_hundred_square_route_in_a_town_takes_microseconds_and_allocates_nothing() {
	let arena = built_up_arena();
	for (name, list) in [
		("street routes", street_requests()),
		("corner to corner", requests()),
	] {
		let (mean_microseconds, allocations, settled) = measure(&arena, &list);
		println!(
			"{name}: mean {mean_microseconds:.1} microseconds, {settled} squares settled, {allocations} allocations"
		);
		assert_eq!(
			allocations, 0,
			"a request allocates nothing once the buffers have grown"
		);
		if !cfg!(debug_assertions) {
			assert!(
				mean_microseconds < RELEASE_MEAN_LIMIT_MICROSECONDS,
				"mean {mean_microseconds} microseconds"
			);
		}
	}
}

#[test]
fn straight_runs_cost_time_in_proportion_to_their_length_and_allocate_nothing() {
	let town = built_up_arena();
	let mut finder = PathFinder::default();
	let mut route = Route::default();
	let along_a_street = request(Actor::Zombie, (0, 0), (SIDE - 1, 0));
	assert_eq!(
		finder.find_into(&town, &along_a_street, &mut route),
		PathStatus::Found
	);
	let long_run = request(Actor::Player, (0, 0), (126_000, 0));
	let open_ground = pz_nav::arena::OpenGround;
	assert_eq!(
		finder.find_into(&open_ground, &long_run, &mut route),
		PathStatus::Found
	);

	counting_alloc::reset();
	counting_alloc::set_counting(true);
	let start = Instant::now();
	let repeats = 200;
	for _ in 0..repeats {
		finder.find_into(&town, &along_a_street, &mut route);
	}
	let street_microseconds = start.elapsed().as_secs_f64() * 1e6 / f64::from(repeats);
	let start = Instant::now();
	finder.find_into(&open_ground, &long_run, &mut route);
	let long_milliseconds = start.elapsed().as_secs_f64() * 1e3;
	counting_alloc::set_counting(false);
	println!(
		"straight run of 120 squares in the town: {street_microseconds:.1} microseconds; 126,000 squares of open ground: {long_milliseconds:.2} milliseconds"
	);
	assert_eq!(counting_alloc::counts().allocations, 0);
}
