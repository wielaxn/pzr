//! The path finder's view of a world built by hand: what each kind of tile and object makes of a square, the cache that follows the
//! world's edits, and routes over the view (spec `spec/sim/navigation.md` N8, N12, N13, N15). The real map is checked by the
//! `nav_map_paths` harness.

use pz_entities::Entities;
use pz_nav::{
	Actor, EdgePiece, NavCache, NavSquare, NavView, Obstacle, PathFinder, PathRequest, PathStatus,
	Route, door_is_open_between,
};
use pz_world::edit::ListPlace;
use pz_world::fake::{FlatObject, FlatWorld, flat_catalog_with_types};
use pz_world::terrain::{ObjectData, ObjectFlags};
use pz_world::{ObjectKind, SquarePos, StateChange};

type Tile = (
	&'static str,
	Option<&'static str>,
	&'static [&'static str],
	&'static [&'static str],
);

const TILES: [Tile; 25] = [
	("floor", None, &["solidfloor"], &[]),
	("wall_n", None, &["collideN", "cutN"], &["WallN"]),
	("wall_w", None, &["collideW", "cutW"], &["WallW"]),
	("tall_fence_n", None, &["collideN", "TallHoppableN"], &[]),
	("low_fence_n", None, &["collideN", "HoppableN"], &[]),
	("low_fence_w", None, &["collideW", "HoppableW"], &[]),
	(
		"partition_n",
		None,
		&["collideN", "HoppableN"],
		&["IsMoveAble"],
	),
	("door_n", Some("doorN"), &["collideN", "doorN"], &[]),
	("door_gap_n", None, &["cutN"], &["DoorWallN"]),
	(
		"garage_door_n",
		Some("doorN"),
		&["collideN", "doorN"],
		&["GarageDoor"],
	),
	("hole_n", None, &["collideN", "WindowN"], &[]),
	("window_n", None, &["windowN", "WindowN"], &[]),
	(
		"window_wall_n",
		None,
		&["collideN", "windowN", "WindowN"],
		&[],
	),
	("crate", None, &["solid"], &[]),
	("sofa", None, &["solidtrans"], &["IsMoveAble"]),
	("bench", None, &["solidtrans"], &["SnowTile"]),
	("hedge", None, &["vegitation", "canBeCut"], &[]),
	("grass", None, &["vegitation", "canBeRemoved"], &[]),
	("sapling", None, &[], &[]),
	("stairs_top_west", Some("stairsTW"), &[], &[]),
	("stairs_middle_west", Some("stairsMW"), &[], &[]),
	("stairs_bottom_west", Some("stairsBW"), &[], &[]),
	("stairs_top_north", Some("stairsTN"), &[], &[]),
	("stairs_middle_north", Some("stairsMN"), &[], &[]),
	("stairs_bottom_north", Some("stairsBN"), &[], &[]),
];

fn plain(sprite: &str) -> FlatObject {
	FlatObject::plain(sprite)
}

fn floor() -> FlatObject {
	plain("floor")
}

/// A world with a floor over `size` by `size` squares on level 0, and `extra` objects on top of the floor of the squares named.
/// Objects put on top of the floor of one square.
type Extra = ((i32, i32, i32), Vec<FlatObject>);

fn world_with(size: i32, extra: &[Extra]) -> FlatWorld {
	let mut world = FlatWorld::new(flat_catalog_with_types(&TILES));
	for y in 0..size {
		for x in 0..size {
			let mut objects = vec![floor()];
			for ((ex, ey, ez), more) in extra {
				if (*ex, *ey, *ez) == (x, y, 0) {
					objects.extend(more.iter().cloned());
				}
			}
			world = world.with_square((x, y, 0), &objects);
		}
	}
	for ((x, y, z), more) in extra.iter().filter(|((_, _, z), _)| *z != 0) {
		let mut objects = vec![floor()];
		objects.extend(more.iter().cloned());
		world = world.with_square((*x, *y, *z), &objects);
	}
	world
}

fn square_at(world: &FlatWorld, x: i32, y: i32, z: i32) -> NavSquare {
	let mut cache = NavCache::new();
	let view = cache.view(world);
	view.nav_square(SquarePos::new(x, y, z))
		.expect("the square exists")
}

fn one_object_square(object: FlatObject) -> NavSquare {
	let world = world_with(8, &[((3, 3, 0), vec![object])]);
	square_at(&world, 3, 3, 0)
}

// N12: what stands on a square.

#[test]
fn bare_ground_has_no_obstacle_and_no_pieces() {
	let square = one_object_square(plain("floor"));
	assert_eq!(square.obstacle, Obstacle::None);
	assert_eq!(
		(square.north, square.west),
		(EdgePiece::None, EdgePiece::None)
	);
}

#[test]
fn a_solid_object_fills_the_square() {
	assert_eq!(one_object_square(plain("crate")).obstacle, Obstacle::Solid);
}

#[test]
fn indoor_furniture_fills_the_square_and_a_park_bench_does_not() {
	assert_eq!(
		one_object_square(plain("sofa")).obstacle,
		Obstacle::Furniture
	);
	assert_eq!(one_object_square(plain("bench")).obstacle, Obstacle::None);
}

#[test]
fn a_hedge_is_vegetation_and_grass_is_nothing() {
	assert_eq!(
		one_object_square(plain("hedge")).obstacle,
		Obstacle::Vegetation
	);
	assert_eq!(one_object_square(plain("grass")).obstacle, Obstacle::None);
}

#[test]
fn a_tree_without_a_solid_tile_is_a_small_tree() {
	let sapling = FlatObject::of_kind("sapling", ObjectKind::Tree);
	assert_eq!(one_object_square(sapling).obstacle, Obstacle::Vegetation);
}

#[test]
fn a_solid_object_decides_before_furniture_and_furniture_before_a_hedge() {
	let crate_and_hedge = world_with(8, &[((3, 3, 0), vec![plain("hedge"), plain("crate")])]);
	assert_eq!(
		square_at(&crate_and_hedge, 3, 3, 0).obstacle,
		Obstacle::Solid
	);
	let sofa_and_hedge = world_with(8, &[((3, 3, 0), vec![plain("hedge"), plain("sofa")])]);
	assert_eq!(
		square_at(&sofa_and_hedge, 3, 3, 0).obstacle,
		Obstacle::Furniture
	);
}

// N12: what stands on an edge.

#[test]
fn a_wall_piece_sits_on_its_own_edge_only() {
	let north = one_object_square(plain("wall_n"));
	assert_eq!(
		(north.north, north.west),
		(EdgePiece::Wall, EdgePiece::None)
	);
	let west = one_object_square(plain("wall_w"));
	assert_eq!((west.north, west.west), (EdgePiece::None, EdgePiece::Wall));
}

#[test]
fn fences_are_low_or_tall_and_an_office_partition_is_nothing() {
	assert_eq!(
		one_object_square(plain("low_fence_n")).north,
		EdgePiece::LowFence
	);
	assert_eq!(
		one_object_square(plain("low_fence_w")).west,
		EdgePiece::LowFence
	);
	assert_eq!(
		one_object_square(plain("tall_fence_n")).north,
		EdgePiece::TallFence
	);
	assert_eq!(
		one_object_square(plain("partition_n")).north,
		EdgePiece::None
	);
}

#[test]
fn a_door_leaf_and_a_gap_for_a_door_are_both_doors() {
	let leaf = FlatObject::of_kind("door_n", ObjectKind::Door);
	assert_eq!(one_object_square(leaf).north, EdgePiece::Door);
	assert_eq!(
		one_object_square(plain("door_gap_n")).north,
		EdgePiece::Door
	);
}

#[test]
fn a_door_leaf_beats_the_wall_it_stands_in() {
	let world = world_with(
		8,
		&[(
			(3, 3, 0),
			vec![
				plain("wall_n"),
				FlatObject::of_kind("door_n", ObjectKind::Door),
			],
		)],
	);
	assert_eq!(square_at(&world, 3, 3, 0).north, EdgePiece::Door);
}

#[test]
fn a_window_in_its_hole_is_a_window_and_the_hole_alone_is_a_hole() {
	let window = FlatObject::of_kind("window_n", ObjectKind::Window);
	let in_hole = world_with(8, &[((3, 3, 0), vec![plain("hole_n"), window])]);
	assert_eq!(
		square_at(&in_hole, 3, 3, 0).north,
		EdgePiece::Window { open: false }
	);
	assert_eq!(
		one_object_square(plain("hole_n")).north,
		EdgePiece::WindowHole
	);
}

#[test]
fn a_window_tile_that_closes_the_edge_itself_is_a_window() {
	let window = FlatObject::of_kind("window_wall_n", ObjectKind::Window);
	assert_eq!(
		one_object_square(window).north,
		EdgePiece::Window { open: false }
	);
}

#[test]
fn a_window_object_alone_on_a_bare_edge_is_a_sash_nobody_crosses() {
	let window = FlatObject::of_kind("window_n", ObjectKind::Window);
	assert_eq!(one_object_square(window).north, EdgePiece::BareSash);
}

// N13: stairs.

fn stairs_world() -> FlatWorld {
	world_with(
		12,
		&[
			((7, 5, 0), vec![plain("stairs_bottom_west")]),
			((6, 5, 0), vec![plain("stairs_middle_west")]),
			((5, 5, 0), vec![plain("stairs_top_west")]),
			((4, 5, 1), vec![]),
			((3, 5, 1), vec![]),
			((8, 2, 0), vec![plain("stairs_bottom_north")]),
			((8, 1, 0), vec![plain("stairs_middle_north")]),
			((8, 0, 0), vec![plain("stairs_top_north")]),
		],
	)
}

#[test]
fn only_the_top_of_a_stairs_leads_up_and_the_landing_above_it_leads_down() {
	let world = stairs_world();
	let step = |x, y, z| square_at(&world, x, y, z).stairs;
	assert_eq!(step(5, 5, 0).up, Some((-1, 0)));
	assert_eq!(step(6, 5, 0).up, None);
	assert_eq!(step(7, 5, 0).up, None);
	assert_eq!(step(4, 5, 1).down, Some((1, 0)));
	assert_eq!(step(3, 5, 1).down, None);
	assert_eq!(step(8, 0, 0).up, Some((0, -1)));
}

#[test]
fn a_route_climbs_a_stairs_and_the_level_changes_after_its_top() {
	let world = stairs_world();
	let mut cache = NavCache::new();
	let view = cache.view(&world);
	let request = PathRequest {
		actor: Actor::Zombie,
		start: SquarePos::new(9, 5, 0),
		goal: SquarePos::new(3, 5, 1),
	};
	let mut route = Route::default();
	let status = PathFinder::default().find_into(&view, &request, &mut route);
	assert_eq!(status, PathStatus::Found);
	assert!(
		(route.length - 6.0).abs() < 1e-9,
		"flat distance only: {}",
		route.length
	);
	let levels: Vec<i32> = route.points.iter().map(|point| point.level).collect();
	assert_eq!(levels.first(), Some(&0));
	assert_eq!(levels.last(), Some(&1));
}

// The cache follows the world's edits.

#[test]
fn an_edit_of_a_chunk_is_seen_by_the_next_question_through_the_same_cache() {
	let mut world = world_with(8, &[]);
	let mut cache = NavCache::new();
	let before = cache
		.view(&world)
		.nav_square(SquarePos::new(2, 2, 0))
		.expect("a square");
	assert_eq!(before.obstacle, Obstacle::None);
	let crate_sprite = world_sprite(&world, "crate");
	let mut entities = Entities::new();
	world
		.editor(&mut entities)
		.place_object(
			SquarePos::new(2, 2, 0),
			ListPlace::End,
			&plain_object(crate_sprite),
		)
		.expect("the square takes the object");
	let after = cache
		.view(&world)
		.nav_square(SquarePos::new(2, 2, 0))
		.expect("a square");
	assert_eq!(after.obstacle, Obstacle::Solid);
	assert_eq!(cache.len(), 1, "one chunk level was worked out, and again");
}

#[test]
fn a_square_in_a_chunk_that_is_not_loaded_is_not_there_and_is_not_remembered() {
	let world = world_with(8, &[]);
	let mut cache = NavCache::new();
	assert!(
		cache
			.view(&world)
			.nav_square(SquarePos::new(100, 100, 0))
			.is_none()
	);
	assert!(cache.is_empty());
}

fn world_sprite(world: &FlatWorld, name: &str) -> pz_world::SpriteId {
	use pz_world::WorldView;
	world.tiles().id(name).expect("a tile of the list")
}

fn plain_object(sprite: pz_world::SpriteId) -> ObjectData {
	ObjectData {
		sprite,
		kind: ObjectKind::Plain,
		flags: ObjectFlags::NONE,
		attached: Box::default(),
	}
}

// N15: ground that is not loaded.

fn route_of(world: &FlatWorld, start: (i32, i32), goal: (i32, i32)) -> (PathStatus, Route) {
	let mut cache = NavCache::new();
	let view = cache.view(world);
	let request = PathRequest {
		actor: Actor::Zombie,
		start: SquarePos::new(start.0, start.1, 0),
		goal: SquarePos::new(goal.0, goal.1, 0),
	};
	let mut route = Route::default();
	let status = PathFinder::default().find_into(&view, &request, &mut route);
	(status, route)
}

#[test]
fn a_goal_on_ground_that_is_not_loaded_is_reached_by_a_straight_run() {
	let world = world_with(8, &[]);
	let (status, route) = route_of(&world, (1, 1), (90_000, 1));
	assert_eq!(status, PathStatus::Found);
	assert!((route.length - 89_999.0).abs() < 1e-6);
}

#[test]
fn a_goal_beyond_a_wall_on_ground_that_is_not_loaded_is_reached_round_the_wall_then_in_a_straight_line()
 {
	let wall: Vec<_> = (1..8).map(|y| ((4, y, 0), vec![plain("crate")])).collect();
	let world = world_with(8, &wall);
	let (status, route) = route_of(&world, (1, 4), (5_000, 4));
	assert_eq!(status, PathStatus::Found);
	let end = route.points.last().expect("a route has points");
	assert_eq!((end.x, end.y), (5_000.5, 4.5));
	assert!(
		route.length > 4_999.0 && route.length < 5_010.0,
		"{}",
		route.length
	);
}

#[test]
fn a_start_that_is_not_loaded_has_no_route() {
	let world = world_with(8, &[]);
	let (status, _) = route_of(&world, (500, 500), (1, 1));
	assert_eq!(status, PathStatus::Failed);
}

// N12 with the state of doors and windows (spec doors-windows D1, W1; navigation N12).

const DOOR_SQUARE: (i32, i32, i32) = (3, 3, 0);
/// Where the object under test sits in the square's list: the floor comes first.
const TESTED_OBJECT: usize = 1;

/// Puts one object on a square with the floor, changes it as the editor does and gives the nav square.
fn square_after(object: FlatObject, changes: &[StateChange]) -> NavSquare {
	let mut world = world_with(8, &[(DOOR_SQUARE, vec![object])]);
	let mut entities = Entities::new();
	let mut editor = world.editor(&mut entities);
	for change in changes {
		editor
			.change_object(SquarePos::from(DOOR_SQUARE), TESTED_OBJECT, change)
			.expect("the change is allowed");
	}
	square_at(&world, 3, 3, 0)
}

fn open() -> StateChange {
	StateChange::Open { keys: vec![] }
}

#[test]
fn a_door_is_a_door_in_every_state_but_an_open_garage_door_is_no_piece() {
	let door = || FlatObject::of_kind("door_n", ObjectKind::Door);
	let garage = || FlatObject::of_kind("garage_door_n", ObjectKind::Door);
	for changes in [
		vec![],
		vec![open()],
		vec![StateChange::Lock],
		vec![StateChange::AddPlank { health: 1000 }],
	] {
		assert_eq!(square_after(door(), &changes).north, EdgePiece::Door);
	}
	assert_eq!(square_after(garage(), &[]).north, EdgePiece::Door);
	assert_eq!(
		square_after(garage(), &[StateChange::Lock]).north,
		EdgePiece::Door
	);
	assert_eq!(square_after(garage(), &[open()]).north, EdgePiece::None);
	assert_eq!(
		square_after(garage(), &[open(), StateChange::Close]).north,
		EdgePiece::Door
	);
}

#[test]
fn only_an_open_window_without_a_barricade_is_an_open_window() {
	let window = || FlatObject::of_kind("window_wall_n", ObjectKind::Window);
	let piece = |changes: &[StateChange]| square_after(window(), changes).north;
	assert_eq!(piece(&[]), EdgePiece::Window { open: false });
	assert_eq!(piece(&[open()]), EdgePiece::Window { open: true });
	assert_eq!(
		piece(&[open(), StateChange::AddPlank { health: 1000 }]),
		EdgePiece::Window { open: false }
	);
	assert_eq!(
		piece(&[StateChange::SmashGlass]),
		EdgePiece::Window { open: false },
		"a smashed window costs what a shut one does"
	);
	assert_eq!(
		piece(&[StateChange::Lock]),
		EdgePiece::Window { open: false }
	);
}

#[test]
fn a_door_opened_by_the_editor_is_seen_through_the_cache_at_once() {
	let mut world = world_with(
		8,
		&[(
			DOOR_SQUARE,
			vec![FlatObject::of_kind("garage_door_n", ObjectKind::Door)],
		)],
	);
	let mut cache = NavCache::new();
	let pos = SquarePos::from(DOOR_SQUARE);
	assert_eq!(
		cache.view(&world).nav_square(pos).map(|s| s.north),
		Some(EdgePiece::Door)
	);
	let mut entities = Entities::new();
	world
		.editor(&mut entities)
		.change_object(pos, TESTED_OBJECT, &open())
		.expect("opens");
	assert_eq!(
		cache.view(&world).nav_square(pos).map(|s| s.north),
		Some(EdgePiece::None)
	);
}

#[test]
fn the_door_on_an_edge_is_asked_from_either_side_and_only_on_its_own_edge() {
	let mut world = world_with(
		8,
		&[(
			DOOR_SQUARE,
			vec![FlatObject::of_kind("door_n", ObjectKind::Door)],
		)],
	);
	let pos = SquarePos::from(DOOR_SQUARE);
	let (north, south) = (SquarePos::new(3, 2, 0), SquarePos::new(3, 4, 0));
	let west = SquarePos::new(2, 3, 0);
	let asked = |world: &FlatWorld| {
		[
			door_is_open_between(world, north, pos),
			door_is_open_between(world, pos, north),
			door_is_open_between(world, pos, south),
			door_is_open_between(world, west, pos),
		]
	};
	assert_eq!(asked(&world), [false; 4]);
	let mut entities = Entities::new();
	world
		.editor(&mut entities)
		.change_object(pos, TESTED_OBJECT, &open())
		.expect("opens");
	assert_eq!(asked(&world), [true, true, false, false]);
}
