//! Melee swings at the objects of the world through the scheduler on the install's animation data (task WPN-9+8c part 2; weapon-melee WM12 to WM14; doors-windows D7):
//! the objects a swing tries by facing, a door's health fall by Strength, a window smashed by a weapon and not by the bare hands, a barricade's five times, a built
//! object and a compost bin, a tree's health and its hits to fell. The player stands on square (10, 10) facing east; what is struck stands on (11, 10).

mod support;

use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};

use pz_actors::ecs::components::known_traits::KnownTraits;
use pz_actors::logic::perks::Perk;
use pz_actors::{AttackReport, Skills};
use pz_animation::logic::swing_objects::{BuiltAt, ReachedObject, objects_reached};
use pz_entities::hecs::Entity;
use pz_items::inventory::{Hand, ItemStore};
use pz_world::ecs::components::{PlacedAt, Thumpable};
use pz_world::ecs::resources::object_health::{DOOR_HEALTH, ObjectHealth};
use pz_world::ecs::resources::state_requests::{StateRequest, StateRequests};
use pz_world::fake::{FlatObject, FlatWorld, flat_catalog_with_types};
use pz_world::{ObjectKind, ObjectState, SquarePos, StateChange, Terrain};
use support::melee_game::{Swing, game_holding_in_world, shove, swing};
use support::player_game::Game;

const SIDE: i32 = 30;
/// The player's square and the one ahead of it to the east.
const PLAYER_SQUARE: (i32, i32) = (10, 10);
const AHEAD: SquarePos = SquarePos {
	x: 11,
	y: 10,
	z: 0,
};
/// The place of the struck object in its square's list: the floor is the first.
const OBJECT: usize = 1;
const STRENGTH_LEVEL: u8 = 5;
const FITNESS_LEVEL: u8 = 5;

/// A kind of object a test puts on a square.
#[derive(Clone, Copy)]
enum Thing {
	/// A door on the west edge of the square.
	WestDoor,
	/// A door on the north edge of the square.
	NorthDoor,
	WestWindow,
	NorthWindow,
	/// A tree of size 4.
	Tree,
}

fn world_with(things: &[((i32, i32), Thing)]) -> FlatWorld {
	let tiles = flat_catalog_with_types(&[
		("floor", None, &["solidfloor"], &[]),
		("door_w", Some("doorW"), &["collideW", "doorW"], &[]),
		("door_n", Some("doorN"), &["collideN", "doorN"], &[]),
		("window_w", None, &["windowW", "WindowW"], &[]),
		("window_n", None, &["windowN", "WindowN"], &[]),
		("tree_4", Some("tree"), &["solid"], &["tree"]),
	]);
	let mut world = FlatWorld::new(tiles);
	for y in 0..SIDE {
		for x in 0..SIDE {
			let mut objects = vec![FlatObject::plain("floor")];
			for ((at_x, at_y), thing) in things {
				if (x, y) == (*at_x, *at_y) {
					objects.push(object_of(*thing));
				}
			}
			world = world.with_square((x, y, 0), &objects);
		}
	}
	world
}

fn object_of(thing: Thing) -> FlatObject {
	match thing {
		Thing::WestDoor => FlatObject::of_kind("door_w", ObjectKind::Door),
		Thing::NorthDoor => FlatObject::of_kind("door_n", ObjectKind::Door),
		Thing::WestWindow => FlatObject::of_kind("window_w", ObjectKind::Window),
		Thing::NorthWindow => FlatObject::of_kind("window_n", ObjectKind::Window),
		Thing::Tree => FlatObject::of_kind("tree_4", ObjectKind::Tree),
	}
}

fn game_with(
	thing: Thing,
	weapon: &str,
	both: bool,
) -> Option<Game> {
	let game = game_holding_in_world(world_with(&[((11, 10), thing)]), 0.0, weapon, both)?;
	game.runner
		.world
		.get::<&mut Skills>(game.player)
		.expect("skills")
		.set_level_debug(Perk::Strength, STRENGTH_LEVEL);
	game.runner
		.world
		.get::<&mut Skills>(game.player)
		.expect("skills")
		.set_level_debug(Perk::Fitness, FITNESS_LEVEL);
	Some(game)
}

/// The health the world has taken from the object at the square ahead, `None` when nothing has hurt it.
fn health_left(game: &Game) -> Option<i32> {
	game.runner.resources.read::<ObjectHealth>().expect("object health").left((AHEAD, OBJECT))
}

/// Gives the object a fresh start: forgets what hurt it.
fn heal(game: &mut Game) {
	game.runner.resources.write::<ObjectHealth>().expect("object health").forget((AHEAD, OBJECT));
}

/// Swings once and lets the world take the damage in its next stage.
fn swing_at_object(game: &mut Game) -> Swing {
	let seen = swing(game);
	game.tick();
	seen
}

fn objects_of_square(game: &Game) -> usize {
	let terrain = game.runner.resources.read::<Terrain>().expect("terrain");
	let view = terrain.view();
	view.square(AHEAD).expect("square").objects().count()
}

fn object_state(game: &Game) -> ObjectState {
	let terrain = game.runner.resources.read::<Terrain>().expect("terrain");
	let view = terrain.view();
	view.object_state(view.square(AHEAD).expect("square").object(OBJECT).expect("object"))
}

// ledger: weapon.melee.objects.001
// spec weapon-melee WM12: the objects a swing reaches by its facing: the doors and windows of the edges the facing points at (north-ish, south-ish, east-ish, west-ish), a
// straight facing one edge and a diagonal two. The eight facings, with a door or a window on each edge of the player's square and the squares south and east.
#[test]
fn the_eight_facings_reach_the_objects_wm12_lists() {
	let world = world_with(&[
		((10, 10), Thing::NorthDoor),
		((11, 10), Thing::WestDoor),
		((10, 11), Thing::NorthWindow),
		((10, 10), Thing::WestWindow),
	]);
	let standing = SquarePos::new(PLAYER_SQUARE.0, PLAYER_SQUARE.1, 0);
	let kinds = |angle: f64| -> Vec<&'static str> {
		objects_reached(&world, standing, angle, &[])
			.iter()
			.map(|object| match object {
				ReachedObject::Door {
					square,
					..
				} => door_name(*square),
				ReachedObject::Window {
					square,
					..
				} => window_name(*square),
				ReachedObject::Tree {
					..
				} => "tree",
				other => panic!("{other:?}"),
			})
			.collect()
	};
	assert_eq!(kinds(0.0), ["west door of the square east"]);
	assert_eq!(kinds(PI), ["west window of the player's square"]);
	assert_eq!(kinds(-FRAC_PI_2), ["north door of the player's square"]);
	assert_eq!(kinds(FRAC_PI_2), ["north window of the square south"]);
	assert_eq!(
		kinds(-FRAC_PI_4),
		["north door of the player's square", "west door of the square east"]
	);
	assert_eq!(
		kinds(FRAC_PI_4),
		["north window of the square south", "west door of the square east"]
	);
	assert_eq!(
		kinds(-3.0 * FRAC_PI_4),
		["north door of the player's square", "west window of the player's square"]
	);
	assert_eq!(
		kinds(3.0 * FRAC_PI_4),
		["north window of the square south", "west window of the player's square"]
	);
}

fn door_name(square: SquarePos) -> &'static str {
	match (square.x, square.y) {
		(10, 10) => "north door of the player's square",
		(11, 10) => "west door of the square east",
		other => panic!("a door at {other:?}"),
	}
}

fn window_name(square: SquarePos) -> &'static str {
	match (square.x, square.y) {
		(10, 10) => "west window of the player's square",
		(10, 11) => "north window of the square south",
		other => panic!("a window at {other:?}"),
	}
}

// spec weapon-melee WM12: a built object is found on the square ahead, the last of the squares' built objects; a tree behind a window on the edge between is out of reach.
#[test]
fn a_built_object_ahead_is_reached_and_a_tree_behind_a_window_is_not() {
	let mut world = game_free_world();
	let standing = SquarePos::new(PLAYER_SQUARE.0, PLAYER_SQUARE.1, 0);
	let first = Entity::from_bits(0x1_0000_0001).expect("an id");
	let second = Entity::from_bits(0x1_0000_0002).expect("an id");
	let built = [
		BuiltAt {
			entity: first,
			square: AHEAD,
		},
		BuiltAt {
			entity: second,
			square: AHEAD,
		},
	];
	let reached = objects_reached(&world, standing, 0.0, &built);
	assert_eq!(
		reached,
		[ReachedObject::Built {
			entity: second,
			square: AHEAD
		}]
	);
	world = world_with(&[((11, 10), Thing::Tree)]);
	let reached = objects_reached(&world, standing, 0.0, &[]);
	assert_eq!(
		reached,
		[ReachedObject::Tree {
			square: AHEAD,
			index: OBJECT
		}]
	);
	world = world_with(&[((11, 10), Thing::Tree), ((11, 10), Thing::WestWindow)]);
	let reached = objects_reached(&world, standing, 0.0, &[]);
	assert!(
		!reached.iter().any(|object| matches!(object, ReachedObject::Tree { .. })),
		"{reached:?}"
	);
}

fn game_free_world() -> FlatWorld {
	world_with(&[])
}

// ledger: weapon.melee.objects.door.001
// spec weapon-melee WM12a, doors-windows D7: an axe swing at a shut door of health 500 at Strength 5 takes 70 or 280 and the swing costs the endurance of the swing and
// 0.625 x 0.004 more; five to nine swings take the door out; the noise is 20 at the door.
#[test]
fn an_axe_swing_takes_70_or_280_from_a_door_and_costs_a_little_more_endurance() {
	let Some(mut air) = game_with(Thing::NorthWindow, "Base.Axe", true) else {
		return;
	};
	// the same swing at nothing: the cost of the swing alone (the window stands on the square's north edge, which the east facing does not try)
	let at_nothing = swing(&mut air);
	let Some(mut game) = game_with(Thing::WestDoor, "Base.Axe", true) else {
		return;
	};
	let first = swing_at_object(&mut game);
	assert_eq!(
		first.noises.iter().filter(|noise| noise.radius == 20).count(),
		1,
		"{:?}",
		first.noises
	);
	let noise = first.noises.iter().find(|noise| noise.radius == 20).expect("the object's noise");
	assert_eq!((noise.x, noise.y, noise.level), (11, 10, 0));
	let extra_cost = at_nothing.endurance_at_hit - first.endurance_at_hit;
	assert!(
		(extra_cost - 0.0025).abs() < 2e-4,
		"the door blow costs 0.625 x 0.004 more: {extra_cost}"
	);
	let mut swings = 1;
	let mut falls = vec![DOOR_HEALTH - health_left(&game).expect("the door was hurt")];
	while objects_of_square(&game) > 1 && swings < 20 {
		let before = health_left(&game).unwrap_or(DOOR_HEALTH);
		swing_at_object(&mut game);
		swings += 1;
		falls.push(before - health_left(&game).unwrap_or(before - 70));
	}
	assert!(falls.iter().all(|fall| *fall == 70 || *fall == 280), "{falls:?}");
	assert!((5..=9).contains(&swings), "{swings} swings: {falls:?}");
	assert_eq!(objects_of_square(&game), 1, "the door is gone");
}

// weapon-melee WM12a: the second case of a door blow is one in ten (the draw itself is tested over 10,000 blows in `object_blows`): a kitchen knife (door damage 1, so
// 2 or 8 at Strength 5) over 2,000 blows, within 0.03 (the window of three standard errors of the sample).
#[test]
fn the_rare_second_door_damage_is_one_blow_in_ten() {
	let Some(mut game) = game_with(Thing::WestDoor, "Base.KitchenKnife", false) else {
		return;
	};
	let blows = 2_000;
	let mut extra = 0;
	for _ in 0..blows {
		heal(&mut game);
		swing_at_object(&mut game);
		match DOOR_HEALTH - health_left(&game).expect("hurt") {
			2 => {}
			8 => extra += 1,
			other => panic!("a knife blow took {other}"),
		}
	}
	let share = f64::from(extra) / f64::from(blows);
	eprintln!("the rare door damage: {extra} of {blows} ({share:.3})");
	assert!((share - 0.10).abs() <= 0.03, "{share}");
}

// ledger: weapon.melee.objects.window.001
// spec weapon-melee WM12b: a bat swing smashes a window at once; the bare-hands shove does nothing to it.
#[test]
fn a_bat_swing_smashes_a_window_and_a_shove_does_not() {
	let Some(mut game) = game_with(Thing::WestWindow, "Base.BaseballBat", true) else {
		return;
	};
	shove(&mut game);
	game.tick();
	assert!(matches!(object_state(&game), ObjectState::Window(window) if !window.smashed));
	let seen = swing_at_object(&mut game);
	assert!(
		matches!(object_state(&game), ObjectState::Window(window) if window.smashed),
		"{seen:?}"
	);
	assert!(seen.noises.iter().any(|noise| noise.radius == 20 && noise.x == 11));
}

fn barricade_health(game: &Game) -> Option<i32> {
	match object_state(game) {
		ObjectState::Door(door) => door.barricade.map(|barricade| barricade.health()),
		ObjectState::Window(window) => window.barricade.map(|barricade| barricade.health()),
		other => panic!("{other:?}"),
	}
}

fn barricade_with_planks(game: &mut Game) {
	let mut requests = game.runner.resources.write::<StateRequests>().expect("state requests");
	let change = |change| StateRequest {
		pos: AHEAD,
		index: OBJECT,
		change,
	};
	requests.0.push(change(StateChange::StartBarricade));
	for _ in 0..4 {
		requests.0.push(change(StateChange::AddPlank {
			health: 1000,
		}));
	}
	drop(requests);
	game.tick();
}

// ledger: weapon.melee.objects.door.001
// spec weapon-melee WM12c, doors-windows D7: 4 planks of 1,000 on a door and axe blows (35, five times 35 from the last plank): 956, 912, 868, 825, 781 and then 1,000 with
// 3 planks, and the door behind is untouched at 500.
#[test]
fn an_axe_takes_five_times_its_door_damage_from_the_last_plank_and_leaves_the_door() {
	let Some(mut game) = game_with(Thing::WestDoor, "Base.Axe", true) else {
		return;
	};
	barricade_with_planks(&mut game);
	assert_eq!(barricade_health(&game), Some(1000));
	let mut seen = Vec::new();
	for _ in 0..6 {
		swing_at_object(&mut game);
		seen.push(barricade_health(&game).expect("the barricade stands"));
	}
	assert_eq!(seen, [956, 912, 868, 825, 781, 1000]);
	assert_eq!(health_left(&game), None, "the door behind the barricade is untouched");
}

// weapon-melee WM12d: a built object takes the weapon's door damage once, a bat (5) 20 blows to take 100, an axe (35) 3; a compost bin the same; the break makes a second noise.
#[test]
fn a_built_object_and_a_compost_bin_take_exactly_the_door_damage_each_blow() {
	for (weapon, both, blows) in [("Base.BaseballBat", true, 20), ("Base.Axe", true, 3)] {
		for compost in [false, true] {
			let Some(mut game) = game_holding_in_world(world_with(&[]), 0.0, weapon, both) else {
				return;
			};
			let thing = if compost {
				Thumpable::compost_bin()
			} else {
				Thumpable::built(100)
			};
			let entity = game.runner.world.spawn((PlacedAt(AHEAD), thing));
			for blow in 1..=blows {
				let seen = swing_at_object(&mut game);
				let noises = seen.noises.iter().filter(|noise| noise.radius == 20).count();
				if blow < blows {
					let health =
						game.runner.world.get::<&Thumpable>(entity).expect("still standing").health;
					let damage = if weapon == "Base.Axe" {
						35
					} else {
						5
					};
					assert_eq!(health, 100 - blow * damage, "{weapon} blow {blow}");
					assert_eq!(noises, 1);
				} else {
					assert!(
						game.runner.world.get::<&Thumpable>(entity).is_err(),
						"{weapon}: destroyed by blow {blow}"
					);
					assert_eq!(noises, 2, "a blow and the break");
				}
			}
		}
	}
}

/// The size-4 tree ahead has `health` left, or the full 160 when nothing has hurt it.
fn tree_health(game: &Game) -> i32 {
	health_left(game).unwrap_or(160)
}

/// The swings an axe in the hands needs to fell the tree ahead (up to `most`).
fn swings_to_fell(
	game: &mut Game,
	most: usize,
) -> usize {
	for count in 1..=most {
		let seen = swing_at_object(game);
		assert!(
			seen.reports.iter().any(|report| matches!(report, AttackReport::TreesStruck { .. })),
			"every swing at a tree reports OnWeaponHitTree: {:?}",
			seen.reports
		);
		if objects_of_square(game) == 1 {
			return count;
		}
	}
	panic!("the tree still stands after {most} swings, health {}", tree_health(game));
}

// ledger: weapon.melee.trees.001
// spec weapon-melee WM13: a size-4 tree (health 160) falls after 5 axe swings (35 each), 4 for an Axeman (52.5), 10 at sharpness 0 (17), and a hammer (tree damage 0) never
// hurts it.
#[test]
fn a_size_four_tree_falls_after_5_axe_swings_4_for_an_axeman_and_10_at_sharpness_0() {
	let Some(mut game) = game_with(Thing::Tree, "Base.Axe", true) else {
		return;
	};
	assert_eq!(swings_to_fell(&mut game, 12), 5);
	let Some(mut game) = game_with(Thing::Tree, "Base.Axe", true) else {
		return;
	};
	game.runner
		.world
		.insert_one(game.player, KnownTraits::from_identifiers(&["base:axeman"]))
		.expect("traits");
	assert_eq!(swings_to_fell(&mut game, 12), 4);
	let Some(mut game) = game_with(Thing::Tree, "Base.Axe", true) else {
		return;
	};
	dull_the_weapon(&mut game);
	assert_eq!(swings_to_fell(&mut game, 14), 10);
	let Some(mut game) = game_with(Thing::Tree, "Base.Hammer", false) else {
		return;
	};
	for _ in 0..5 {
		let seen = swing_at_object(&mut game);
		assert!(
			seen.reports.iter().any(|report| matches!(report, AttackReport::TreesStruck { .. }))
		);
	}
	assert_eq!(health_left(&game), None, "a hammer does nothing to a tree");
}

fn dull_the_weapon(game: &mut Game) {
	let container =
		game.runner.world.get::<&pz_actors::Inventory>(game.player).expect("inventory").container;
	let mut items = game.runner.resources.write::<ItemStore>().expect("items");
	let held = items.hand_item(container, Hand::Primary).expect("the axe");
	items.item_mut(held).weapon_mut().expect("a weapon").wear_mut().set_sharpness(0.0);
}

// weapon-melee WM13: the health of the tree falls by 35 a swing, floored: 160, 125, 90, 55, 20, then down.
#[test]
fn the_health_of_a_tree_falls_by_the_axes_blow_each_swing() {
	let Some(mut game) = game_with(Thing::Tree, "Base.Axe", true) else {
		return;
	};
	let mut left = Vec::new();
	for _ in 0..4 {
		swing_at_object(&mut game);
		left.push(tree_health(&game));
	}
	assert_eq!(left, [125, 90, 55, 20]);
}

// weapon-melee WM13: a swing at a size-2 tree (health 40): two swings with the axe.
#[test]
fn a_swing_at_a_zombie_and_a_tree_hits_both_and_counts_as_hitting_a_tree() {
	let Some(mut game) = game_with(Thing::Tree, "Base.Axe", true) else {
		return;
	};
	let target = support::melee_game::place_target(
		&mut game,
		1.0,
		0.0,
		pz_actors::combat::hit_list::TargetPosture::Standing,
	);
	let _ = target;
	let seen = swing_at_object(&mut game);
	assert_eq!(seen.hits.len(), 1, "the zombie is hit: {seen:?}");
	assert!(
		seen.reports.iter().any(|report| matches!(report, AttackReport::TreesStruck { .. })),
		"{:?}",
		seen.reports
	);
	assert!(health_left(&game).is_some(), "and the tree is hurt");
}
