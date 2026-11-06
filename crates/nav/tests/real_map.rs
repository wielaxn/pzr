//! The path finder over the real map the world builds from the install (spec `navigation.md` N12 and N13, the oracle's routes in real
//! buildings). The whole comparison is the `nav_map_paths` harness; these are the cases that show the view reads the real tiles, and that
//! an edit of the real world reaches the next route. Skipped when the install is not available.

use std::path::PathBuf;

use pz_entities::Entities;
use pz_nav::{Actor, NavCache, PathFinder, PathRequest, PathStatus, Route};
use pz_probe_kit::config::{oracle_install, repo_root};
use pz_world::edit::ListPlace;
use pz_world::terrain::{ObjectData, ObjectFlags};
use pz_world::{
	ErosionSetup, ObjectKind, SquareArea, SquarePos, WorldBuilder, WorldLoad, WorldMap,
	WorldRecipe, WorldView,
};

/// The stairs of the second building of the oracle's `map_levels` case: their foot, and the landing above their top.
const STAIRS_FOOT: (i32, i32) = (10915, 9750);
const STAIRS_LANDING: (i32, i32) = (10908, 9750);
/// The flat distance the oracle's route has along these stairs (7.000, a change of level adds nothing).
const STAIRS_ROUTE_LENGTH: f64 = 7.0;
/// A window of a shop front with a bench on each of its squares, and the door a few squares along the front (oracle: the player's
/// route from the bench square to the square inside is 7.000 through the door, a zombie climbs the window in 1.000).
const BENCH_WINDOW_OUTSIDE: (i32, i32) = (10613, 9444);
const BENCH_WINDOW_INSIDE: (i32, i32) = (10613, 9443);
/// The stairs of the first building of the oracle's `map_levels` case: a square outside it, the landing above the top of the stairs, and
/// the square before the foot of the stairs (the oracle puts a solid container there and both requests fail).
const FIRST_STAIRS_OUTSIDE: (i32, i32) = (10840, 9799);
const FIRST_STAIRS_LANDING: (i32, i32) = (10834, 9799);
const FIRST_STAIRS_BEFORE_FOOT: (i32, i32) = (10838, 9799);
const SOLID_CONTAINER_SPRITE: &str = "trashcontainers_01_14";

fn real_world() -> Option<WorldMap> {
	let Ok(install) = oracle_install() else {
		eprintln!("skipped: no oracle install");
		return None;
	};
	let mut setup = ErosionSetup::default_in(&repo_root());
	setup.draw_table = PathBuf::from("/nonexistent/draw-table.bin");
	let Ok(mut world) = WorldBuilder::build(WorldRecipe::new(&install, setup)) else {
		eprintln!("skipped: the world did not build");
		return None;
	};
	for centre in [STAIRS_FOOT, BENCH_WINDOW_OUTSIDE, FIRST_STAIRS_OUTSIDE] {
		world.ensure_area(SquareArea::around(centre.0, centre.1, 30));
	}
	Some(world)
}

fn ask(
	world: &WorldMap,
	cache: &mut NavCache,
	actor: Actor,
	start: SquarePos,
	goal: SquarePos,
) -> (PathStatus, Route) {
	let request = PathRequest { actor, start, goal };
	let mut route = Route::default();
	let status = PathFinder::default().find_into(&cache.view(world), &request, &mut route);
	(status, route)
}

fn stairs_request() -> (SquarePos, SquarePos) {
	(
		SquarePos::new(STAIRS_FOOT.0, STAIRS_FOOT.1, 0),
		SquarePos::new(STAIRS_LANDING.0, STAIRS_LANDING.1, 1),
	)
}

#[test]
fn n13_a_route_climbs_the_stairs_of_a_real_building() {
	let Some(world) = real_world() else { return };
	let (start, goal) = stairs_request();
	for actor in [Actor::Zombie, Actor::Player] {
		let (status, route) = ask(&world, &mut NavCache::new(), actor, start, goal);
		assert_eq!(status, PathStatus::Found, "{actor:?}");
		assert!((route.length - STAIRS_ROUTE_LENGTH).abs() < 0.002);
		let levels: Vec<i32> = route.points.iter().map(|point| point.level).collect();
		assert_eq!(
			levels,
			vec![0, 0, 1, 1],
			"the level changes after the top of the stairs"
		);
	}
}

#[test]
fn n13_a_solid_object_on_the_square_before_the_foot_of_the_stairs_fails_the_request_until_it_is_taken_away()
 {
	let Some(mut world) = real_world() else {
		return;
	};
	let start = SquarePos::new(FIRST_STAIRS_OUTSIDE.0, FIRST_STAIRS_OUTSIDE.1, 0);
	let goal = SquarePos::new(FIRST_STAIRS_LANDING.0, FIRST_STAIRS_LANDING.1, 1);
	let before_foot = SquarePos::new(FIRST_STAIRS_BEFORE_FOOT.0, FIRST_STAIRS_BEFORE_FOOT.1, 0);
	let mut cache = NavCache::new();
	let found = |world: &WorldMap, cache: &mut NavCache, actor| {
		ask(world, cache, actor, start, goal).0 == PathStatus::Found
	};
	assert!(found(&world, &mut cache, Actor::Zombie) && found(&world, &mut cache, Actor::Player));
	let sprite = world
		.tiles()
		.id(SOLID_CONTAINER_SPRITE)
		.expect("a tile of the install");
	let container = ObjectData {
		sprite,
		kind: ObjectKind::Plain,
		flags: ObjectFlags::NONE,
		attached: Box::default(),
	};
	let mut entities = Entities::new();
	let index = world
		.editor(&mut entities)
		.place_object(before_foot, ListPlace::End, &container)
		.expect("the square is loaded");
	assert!(
		!found(&world, &mut cache, Actor::Zombie),
		"the zombie's request fails"
	);
	assert!(
		!found(&world, &mut cache, Actor::Player),
		"the player's request fails"
	);
	world
		.editor(&mut entities)
		.remove_object(before_foot, index)
		.expect("the container is there");
	assert!(
		found(&world, &mut cache, Actor::Zombie),
		"taking it away opens the way again"
	);
}

#[test]
fn n12_the_players_way_from_a_bench_to_the_inside_goes_by_the_door_and_the_zombie_climbs_the_window()
 {
	let Some(world) = real_world() else { return };
	let start = SquarePos::new(BENCH_WINDOW_OUTSIDE.0, BENCH_WINDOW_OUTSIDE.1, 0);
	let goal = SquarePos::new(BENCH_WINDOW_INSIDE.0, BENCH_WINDOW_INSIDE.1, 0);
	let (status, route) = ask(&world, &mut NavCache::new(), Actor::Zombie, start, goal);
	assert_eq!(status, PathStatus::Found);
	assert!((route.length - 1.0).abs() < 0.002);
	let (status, route) = ask(&world, &mut NavCache::new(), Actor::Player, start, goal);
	assert_eq!(status, PathStatus::Found);
	assert!((route.length - 7.0).abs() < 0.002, "{}", route.length);
}
