//! The rules of `spec/sim/navigation.md` on small hand-built arenas, with the numbers the oracle measured (rule ids in the names).
//! The bigger comparison with the oracle's own routes is the `nav_paths` harness.

use pz_nav::arena::{Arena, OpenGround, Side};
use pz_nav::{
	Actor, CornerFlags, EdgePiece, NavView, Obstacle, PathAnswer, PathFinder, PathRequest, Route,
	VehicleHull,
};
use pz_world::view::SquarePos;

const ZOMBIE: Actor = Actor::Zombie;
const PLAYER: Actor = Actor::Player;
const TOLERANCE: f64 = 0.002;

fn ask(view: &dyn NavView, actor: Actor, from: (i32, i32), to: (i32, i32)) -> PathAnswer {
	ask_at_levels(view, actor, (from.0, from.1, 0), (to.0, to.1, 0))
}

fn ask_at_levels(
	view: &dyn NavView,
	actor: Actor,
	from: (i32, i32, i32),
	to: (i32, i32, i32),
) -> PathAnswer {
	let request = PathRequest {
		actor,
		start: SquarePos::new(from.0, from.1, from.2),
		goal: SquarePos::new(to.0, to.1, to.2),
	};
	PathFinder::default().find(view, &request)
}

fn route(answer: PathAnswer) -> Route {
	match answer {
		PathAnswer::Found(route) => route,
		other => panic!("expected a route, got {other:?}"),
	}
}

fn length(view: &dyn NavView, actor: Actor, from: (i32, i32), to: (i32, i32)) -> f64 {
	route(ask(view, actor, from, to)).length
}

fn assert_length(actual: f64, expected: f64) {
	assert!(
		(actual - expected).abs() <= TOLERANCE,
		"length {actual}, expected {expected}"
	);
}

fn wall_west_of_column(arena: &mut Arena, column: i32, rows: std::ops::RangeInclusive<i32>) {
	for y in rows {
		arena.set_edge(column, y, Side::West, EdgePiece::Wall);
	}
}

/// The rows of an arena of `height` rows and the ring round it.
fn all_rows(height: i32) -> std::ops::Range<i32> {
	-pz_nav::arena::RING_SQUARES..height + pz_nav::arena::RING_SQUARES
}

fn points_of(route: &Route) -> Vec<(f32, f32, i32, u32)> {
	route
		.points
		.iter()
		.map(|p| (p.x, p.y, p.level, p.flags.0))
		.collect()
}

#[test]
fn n1_open_ground_is_the_straight_line_for_both_kinds() {
	let arena = Arena::new(14, 14);
	for actor in [ZOMBIE, PLAYER] {
		assert_length(length(&arena, actor, (2, 2), (4, 2)), 2.0);
		assert_length(length(&arena, actor, (2, 2), (10, 10)), 11.314);
		assert_length(length(&arena, actor, (2, 2), (11, 9)), 11.402);
	}
}

#[test]
fn n1_start_and_goal_in_one_square_is_arrived() {
	let arena = Arena::new(14, 14);
	assert_eq!(ask(&arena, ZOMBIE, (3, 3), (3, 3)), PathAnswer::Arrived);
}

#[test]
fn n3_a_zombie_goes_round_a_wall_by_single_steps() {
	for (edges, expected) in [(3, 7.657), (5, 9.071), (7, 11.071), (9, 13.071)] {
		let mut arena = Arena::new(14, 14);
		let top = 2;
		wall_west_of_column(&mut arena, 6, top..=top + edges - 1);
		let middle = top + edges / 2;
		assert_length(length(&arena, ZOMBIE, (3, middle), (9, middle)), expected);
	}
}

#[test]
fn n3_a_wall_on_north_edges_and_an_l_shaped_wall() {
	let mut arena = Arena::new(14, 14);
	for x in 3..=9 {
		arena.set_edge(x, 6, Side::North, EdgePiece::Wall);
	}
	assert_length(length(&arena, ZOMBIE, (6, 3), (6, 9)), 11.071);
	let mut arena = Arena::new(14, 14);
	wall_west_of_column(&mut arena, 6, 2..=7);
	for x in 6..=10 {
		arena.set_edge(x, 8, Side::North, EdgePiece::Wall);
	}
	assert_length(length(&arena, ZOMBIE, (3, 5), (8, 5)), 10.657);
}

#[test]
fn n4_the_players_route_round_a_wall_is_shorter_than_the_zombies() {
	for (edges, expected) in [(3, 7.434), (5, 8.848), (7, 10.472), (9, 12.216)] {
		let mut arena = Arena::new(14, 14);
		wall_west_of_column(&mut arena, 6, 2..=2 + edges - 1);
		let middle = 2 + edges / 2;
		assert_length(length(&arena, PLAYER, (3, middle), (9, middle)), expected);
	}
}

#[test]
fn n5_blocked_squares_are_gone_round_or_through_a_gap() {
	let mut arena = Arena::new(14, 14);
	arena.set_obstacle(6, 5, Obstacle::Solid);
	assert_length(length(&arena, ZOMBIE, (3, 5), (9, 5)), 6.828);
	let mut arena = Arena::new(14, 14);
	for y in [2, 3, 4, 6, 7, 8] {
		arena.set_obstacle(6, y, Obstacle::Solid);
	}
	for actor in [ZOMBIE, PLAYER] {
		assert_length(length(&arena, actor, (3, 5), (9, 5)), 6.0);
	}
}

#[test]
fn n5_n9_a_row_of_player_built_blocks_lets_the_zombie_cut_corners_one_way() {
	let mut arena = Arena::new(14, 14);
	for y in 3..=7 {
		arena.set_obstacle(6, y, Obstacle::ThumpBlock);
	}
	assert_length(length(&arena, ZOMBIE, (3, 5), (9, 5)), 9.071);
	let mut arena = Arena::new(14, 14);
	arena.set_obstacle(6, 5, Obstacle::ThumpBlock);
	arena.set_obstacle(7, 6, Obstacle::ThumpBlock);
	assert_length(length(&arena, ZOMBIE, (5, 6), (8, 5)), 4.828);
}

fn sealed_room(west_piece: Option<(i32, EdgePiece)>) -> Arena {
	let mut arena = Arena::new(14, 14);
	for x in 4..=8 {
		arena.set_edge(x, 4, Side::North, EdgePiece::ThumpWall);
		arena.set_edge(x, 9, Side::North, EdgePiece::ThumpWall);
	}
	for y in 4..=8 {
		arena.set_edge(4, y, Side::West, EdgePiece::ThumpWall);
		arena.set_edge(9, y, Side::West, EdgePiece::ThumpWall);
	}
	if let Some((row, piece)) = west_piece {
		arena.set_edge(4, row, Side::West, piece);
	}
	arena
}

#[test]
fn n6_a_sealed_room_is_entered_through_the_wall_by_a_zombie_only() {
	let arena = sealed_room(None);
	assert_length(length(&arena, ZOMBIE, (1, 6), (6, 6)), 5.0);
	assert_eq!(ask(&arena, PLAYER, (1, 6), (6, 6)), PathAnswer::Failed);
}

#[test]
fn n6_doors_never_lengthen_a_route_and_a_bare_sash_is_not_crossed() {
	let arena = sealed_room(Some((6, EdgePiece::Door)));
	for actor in [ZOMBIE, PLAYER] {
		assert_length(length(&arena, actor, (1, 6), (6, 6)), 5.0);
		assert_length(length(&arena, actor, (6, 6), (1, 6)), 5.0);
	}
	let arena = sealed_room(Some((6, EdgePiece::BareSash)));
	assert_length(length(&arena, ZOMBIE, (1, 6), (6, 6)), 5.828);
	assert_eq!(ask(&arena, PLAYER, (1, 6), (6, 6)), PathAnswer::Failed);
}

#[test]
fn n7_a_route_has_points_only_at_turns_and_flags_the_square_after_a_crossing() {
	let mut arena = Arena::new(14, 14);
	arena.set_edge(5, 3, Side::West, EdgePiece::Door);
	let through_door = route(ask(&arena, ZOMBIE, (2, 3), (8, 3)));
	assert_eq!(
		points_of(&through_door),
		vec![
			(2.5, 3.5, 0, 0),
			(4.5, 3.5, 0, 0),
			(5.5, 3.5, 0, 65536),
			(8.5, 3.5, 0, 0)
		]
	);
	let flagged = through_door.points[2].flags;
	assert!(flagged.contains(CornerFlags::CROSSING));
	let mut walled = Arena::new(14, 14);
	wall_west_of_column(&mut walled, 6, 2..=4);
	let turns = route(ask(&walled, ZOMBIE, (3, 3), (9, 3))).points;
	assert_eq!((turns[0].x, turns[0].y), (3.5, 3.5));
	assert_eq!(
		(turns[turns.len() - 1].x, turns[turns.len() - 1].y),
		(9.5, 3.5)
	);
	for three in turns.windows(3) {
		let before = (three[1].x - three[0].x, three[1].y - three[0].y);
		let after = (three[2].x - three[1].x, three[2].y - three[1].y);
		assert!(
			before.0 * after.1 - before.1 * after.0 != 0.0,
			"a point on a straight piece: {three:?}"
		);
	}
}

#[test]
fn n9_a_diagonal_step_needs_free_sides_and_clear_corner_edges() {
	let mut arena = Arena::new(14, 14);
	arena.set_edge(5, 5, Side::West, EdgePiece::Wall);
	assert_length(length(&arena, ZOMBIE, (4, 4), (5, 5)), 2.0);
	let mut arena = Arena::new(14, 14);
	arena.set_obstacle(5, 4, Obstacle::Solid);
	assert_length(length(&arena, ZOMBIE, (4, 4), (5, 5)), 2.0);
	let mut arena = Arena::new(14, 14);
	arena.set_obstacle(5, 4, Obstacle::Vegetation);
	assert_length(length(&arena, ZOMBIE, (4, 4), (5, 5)), 1.414);
}

#[test]
fn n9_a_full_square_piece_beside_a_step_stops_the_player_and_stops_the_zombie_in_two_directions_only()
 {
	let mut arena = Arena::new(14, 14);
	arena.set_obstacle(5, 4, Obstacle::ThumpBlock);
	assert_length(length(&arena, PLAYER, (4, 4), (5, 5)), 2.0);
	assert_length(length(&arena, ZOMBIE, (4, 4), (5, 5)), 2.0);
	assert_length(length(&arena, ZOMBIE, (4, 5), (5, 4)), 1.414);
}

#[test]
fn n11_the_players_route_is_the_zombies_with_its_corners_smoothed() {
	let mut arena = Arena::new(14, 14);
	wall_west_of_column(&mut arena, 6, 2..=8);
	let zombie = length(&arena, ZOMBIE, (3, 5), (9, 5));
	let player = length(&arena, PLAYER, (3, 5), (9, 5));
	assert_length(zombie, 11.071);
	assert_length(player, 10.472);
}

#[test]
fn n12_a_zombie_crosses_a_player_built_wall_only_when_the_way_round_is_long() {
	let mut arena = Arena::new(14, 14);
	arena.set_edge(6, 5, Side::West, EdgePiece::ThumpWall);
	assert_length(length(&arena, ZOMBIE, (3, 5), (9, 5)), 6.828);
	let mut arena = Arena::new(14, 14);
	wall_with_one_thump_edge(&mut arena, -1..12);
	let round = length(&arena, ZOMBIE, (3, 5), (9, 5));
	assert!(
		round > 15.0,
		"a detour of 9 or so is gone round, got {round}"
	);
	let mut arena = Arena::new(14, 14);
	wall_with_one_thump_edge(&mut arena, all_rows(14));
	assert_length(length(&arena, ZOMBIE, (3, 5), (9, 5)), 6.0);
	assert_eq!(ask(&arena, PLAYER, (3, 5), (9, 5)), PathAnswer::Failed);
}

/// A line of map wall on the rows, with one player-built edge in it at row 5.
fn wall_with_one_thump_edge(arena: &mut Arena, rows: std::ops::Range<i32>) {
	for y in rows {
		arena.set_edge(6, y, Side::West, EdgePiece::Wall);
	}
	arena.set_edge(6, 5, Side::West, EdgePiece::ThumpWall);
}

#[test]
fn n12_the_player_avoids_a_bush_for_a_short_detour_and_a_zombie_ignores_it() {
	let mut arena = Arena::new(14, 14);
	arena.set_obstacle(6, 5, Obstacle::Vegetation);
	assert_length(length(&arena, ZOMBIE, (3, 5), (9, 5)), 6.0);
	assert_length(length(&arena, PLAYER, (3, 5), (9, 5)), 6.828);
}

/// A crate with a bush or another crate above and below it, so that a route has to go round all three or through a bush.
fn crate_between(beside: Obstacle) -> Arena {
	let mut arena = Arena::new(14, 14);
	arena.set_obstacle(6, 5, Obstacle::Solid);
	arena.set_obstacle(6, 4, beside);
	arena.set_obstacle(6, 6, beside);
	arena
}

#[test]
fn n12_a_zombie_crosses_a_bush_on_a_straight_line_but_goes_round_it_on_a_grid_route() {
	// Real map: the zombie's grid routes went round hedge squares at a detour of 1.4 (stairs of map_levels); the arena's
	// straight lines of bushes were crossed at every detour (6.000).
	let with_bushes = crate_between(Obstacle::Vegetation);
	let with_crates = crate_between(Obstacle::Solid);
	let round = length(&with_crates, ZOMBIE, (3, 5), (9, 5));
	assert_length(length(&with_bushes, ZOMBIE, (3, 5), (9, 5)), round);
	assert!(
		round < 6.0 + 5.0,
		"the way round is shorter than the bush's cost"
	);
}

#[test]
fn n12_windows_cost_the_player_and_free_pieces_cost_nobody() {
	let walled_with = |piece| {
		let mut arena = Arena::new(14, 14);
		wall_west_of_column(&mut arena, 6, all_rows(14).start..=all_rows(14).end - 1);
		arena.set_edge(6, 5, Side::West, piece);
		arena
	};
	for piece in [EdgePiece::Door, EdgePiece::LowFence] {
		for actor in [ZOMBIE, PLAYER] {
			assert_length(length(&walled_with(piece), actor, (3, 5), (9, 5)), 6.0);
		}
	}
	// a window is the player's last resort: crossed when there is no other way, avoided when there is one
	let shut = walled_with(EdgePiece::Window { open: false });
	assert_length(length(&shut, ZOMBIE, (3, 5), (9, 5)), 6.0);
	assert_length(length(&shut, PLAYER, (3, 5), (9, 5)), 6.0);
	let mut short_wall = Arena::new(14, 14);
	short_wall.set_edge(6, 5, Side::West, EdgePiece::Window { open: true });
	assert!(
		length(&short_wall, PLAYER, (3, 5), (9, 5)) > 6.3,
		"the player goes round an open window"
	);
}

#[test]
fn n12_a_tall_fence_and_a_map_wall_are_never_crossed() {
	for piece in [EdgePiece::TallFence, EdgePiece::Wall] {
		let mut arena = Arena::new(14, 14);
		arena.set_edge(6, 5, Side::West, piece);
		assert!(length(&arena, ZOMBIE, (3, 5), (9, 5)) > 6.5);
	}
}

fn stairs_arena() -> Arena {
	let mut arena = Arena::with_levels(14, 6, 2);
	arena.set_stairs_top(3, 2, 0, -1, 0);
	arena
}

#[test]
fn n13_a_route_climbs_a_stairs_and_counts_only_the_flat_distance() {
	let arena = stairs_arena();
	for actor in [ZOMBIE, PLAYER] {
		let route = route(ask_at_levels(&arena, actor, (9, 2, 0), (2, 2, 1)));
		assert_length(route.length, 7.0);
		assert_eq!(
			points_of(&route),
			vec![(9.5, 2.5, 0, 0), (3.5, 2.5, 0, 0), (2.5, 2.5, 1, 0)]
		);
	}
	let down = route(ask_at_levels(&arena, ZOMBIE, (2, 2, 1), (9, 2, 0)));
	assert_length(down.length, 7.0);
}

#[test]
fn n13_no_stairs_means_no_route_between_levels_and_a_solid_before_the_foot_blocks_it() {
	let arena = Arena::with_levels(14, 6, 2);
	assert_eq!(
		ask_at_levels(&arena, ZOMBIE, (9, 2, 0), (2, 2, 1)),
		PathAnswer::Failed
	);
	let mut blocked = Arena::with_levels(14, 6, 2);
	blocked.set_stairs_top(3, 2, 0, -1, 0);
	for y in all_rows(6) {
		blocked.set_obstacle(7, y, Obstacle::Solid);
	}
	assert_eq!(
		ask_at_levels(&blocked, ZOMBIE, (9, 2, 0), (2, 2, 1)),
		PathAnswer::Failed
	);
}

#[test]
fn n15_a_route_may_be_any_length() {
	assert_length(length(&OpenGround, ZOMBIE, (0, 0), (30_000, 0)), 30_000.0);
	assert_length(length(&OpenGround, PLAYER, (0, 0), (126_000, 0)), 126_000.0);
}

#[test]
fn n15_the_start_or_goal_on_a_solid_fails_and_soft_squares_may_end_a_route() {
	let mut arena = Arena::new(14, 14);
	arena.set_obstacle(6, 5, Obstacle::Solid);
	for actor in [ZOMBIE, PLAYER] {
		assert_eq!(ask(&arena, actor, (3, 5), (6, 5)), PathAnswer::Failed);
		assert_eq!(ask(&arena, actor, (6, 5), (3, 5)), PathAnswer::Failed);
	}
	for (obstacle, zombie_ok, player_ok) in [
		(Obstacle::Vegetation, true, true),
		(Obstacle::ThumpBlock, true, false),
		(Obstacle::LitFire, true, false),
	] {
		let mut arena = Arena::new(14, 14);
		arena.set_obstacle(6, 5, obstacle);
		let found = |actor| matches!(ask(&arena, actor, (3, 5), (6, 5)), PathAnswer::Found(_));
		assert_eq!(
			(found(ZOMBIE), found(PLAYER)),
			(zombie_ok, player_ok),
			"{obstacle:?}"
		);
	}
}

#[test]
fn n15_a_goal_inside_a_ring_of_map_wall_fails_for_both() {
	let mut arena = Arena::new(14, 14);
	for x in 5..=7 {
		arena.set_edge(x, 4, Side::North, EdgePiece::Wall);
		arena.set_edge(x, 7, Side::North, EdgePiece::Wall);
	}
	for y in 4..=6 {
		arena.set_edge(5, y, Side::West, EdgePiece::Wall);
		arena.set_edge(8, y, Side::West, EdgePiece::Wall);
	}
	for actor in [ZOMBIE, PLAYER] {
		assert_eq!(ask(&arena, actor, (1, 5), (6, 5)), PathAnswer::Failed);
	}
}

#[test]
fn the_same_request_gives_the_same_route_every_time_and_on_a_fresh_finder() {
	let mut arena = Arena::new(14, 14);
	wall_west_of_column(&mut arena, 6, 2..=9);
	arena.set_obstacle(4, 4, Obstacle::Solid);
	arena.set_obstacle(8, 8, Obstacle::Vegetation);
	let request = |actor| PathRequest {
		actor,
		start: SquarePos::new(1, 1, 0),
		goal: SquarePos::new(12, 11, 0),
	};
	for actor in [ZOMBIE, PLAYER] {
		let mut reused = PathFinder::default();
		let first = reused.find(&arena, &request(actor));
		let second = reused.find(&arena, &request(actor));
		let fresh = PathFinder::default().find(&arena, &request(actor));
		assert_eq!(first, second);
		assert_eq!(first, fresh);
	}
}

/// The parked car of the oracle's first hull case (a car facing north, a few degrees off its axis), its pose as the oracle recorded it:
/// position (6, 6), forward (0.07504, -0.99718), script width 1.62 and length 4.74, no offset of the centre of mass along the length.
fn parked_car() -> Arena {
	let mut arena = Arena::new(14, 14);
	arena.add_hull(VehicleHull::rectangle(
		(6.0, 6.0),
		(0.07504, -0.99718),
		1.62,
		4.74,
		0,
	));
	arena
}

#[test]
fn n27_a_straight_run_clear_of_the_vehicle_is_taken_and_one_that_is_not_goes_along_its_outline() {
	let arena = parked_car();
	assert_length(length(&arena, ZOMBIE, (1, 9), (12, 9)), 11.0);
	assert_length(length(&arena, ZOMBIE, (3, 1), (3, 12)), 11.0);
	assert_length(length(&arena, ZOMBIE, (1, 3), (12, 3)), 11.003);
	assert_length(length(&arena, ZOMBIE, (1, 5), (12, 5)), 12.44);
	assert_length(length(&arena, ZOMBIE, (5, 1), (5, 12)), 11.234);
}

#[test]
fn n27_the_corner_points_round_a_vehicle_leave_the_square_centres() {
	let arena = parked_car();
	let round = route(ask(&arena, ZOMBIE, (1, 5), (12, 5)));
	let off_centre = round
		.points
		.iter()
		.filter(|p| p.x.fract() != 0.5 || p.y.fract() != 0.5)
		.count();
	assert!(
		off_centre >= 2,
		"the outline corners are corner points: {:?}",
		points_of(&round)
	);
}
