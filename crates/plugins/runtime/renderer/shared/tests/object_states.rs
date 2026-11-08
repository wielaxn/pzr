//! A door the game opens is drawn with the open picture of its sheet and a light switch the game turns on draws its lit picture, read
//! from the world's `object_state` (spec `spec/render/objects.md` D4, `spec/render/lighting.md` Li7).

use std::path::Path;

use pz_render_shared::world::{RenderTables, RenderWorld};
use pz_world::fake::{FlatObject, flat_catalog};
use pz_world::types::Entities;
use pz_world::{FlatWorld, ObjectKind, SquarePos, StateChange};

const CLOSED_DOOR: &str = "fixtures_doors_01_4";
const OPEN_DOOR: &str = "fixtures_doors_01_6";
const INDOOR_LAMP: &str = "lighting_indoor_01_2";
const OUTDOOR_LAMP: &str = "lighting_outdoor_01_41";
const OUTDOOR_LAMP_LIT: &str = "lighting_outdoor_01_on_41";
const INDOOR_LAMP_LIT: &str = "lighting_indoor_01_on_2";
const HERE: (i32, i32, i32) = (4, 4, 0);
/// The tested object follows the floor in the square's list.
const TESTED: usize = 1;

fn world(object: FlatObject) -> FlatWorld {
	let tiles = flat_catalog(&[
		("floor_0", &[], &[]),
		(CLOSED_DOOR, &["doorW"], &[]),
		(OPEN_DOOR, &["doorW", "open"], &[]),
		(INDOOR_LAMP, &[], &[]),
		(INDOOR_LAMP_LIT, &[], &[]),
		(OUTDOOR_LAMP, &[], &[]),
		(OUTDOOR_LAMP_LIT, &[], &[]),
	]);
	FlatWorld::new(tiles).with_square(HERE, &[FlatObject::plain("floor_0"), object])
}

fn drawn(world: &FlatWorld) -> (String, Option<String>) {
	let tables = RenderTables::open(Path::new("/nonexistent-install"));
	let render_world = RenderWorld::new(world, &tables);
	let square = render_world.square_at(HERE.0, HERE.1, HERE.2).expect("the square is loaded");
	let object = &square.objects[TESTED];
	(object.shown.clone(), object.lamp_overlay.clone())
}

/// The world and the entity store its edits promote objects into.
struct Scene {
	world: FlatWorld,
	entities: Entities,
}

fn scene(object: FlatObject) -> Scene {
	Scene {
		world: world(object),
		entities: Entities::new(),
	}
}

fn change(
	scene: &mut Scene,
	change: StateChange,
) {
	scene
		.world
		.editor(&mut scene.entities)
		.change_object(SquarePos::from(HERE), TESTED, &change)
		.expect("the change is allowed");
}

// spec: objects D4.
#[test]
fn a_door_the_game_opens_shows_its_open_picture_and_shut_again_its_closed_one() {
	let mut scene = scene(FlatObject::of_kind(CLOSED_DOOR, ObjectKind::Door));
	assert_eq!(drawn(&scene.world).0, CLOSED_DOOR);
	change(
		&mut scene,
		StateChange::Open {
			keys: vec![],
		},
	);
	assert_eq!(drawn(&scene.world).0, OPEN_DOOR);
	change(&mut scene, StateChange::Close);
	assert_eq!(drawn(&scene.world).0, CLOSED_DOOR);
}

// spec: lighting Li7: outdoor lamps start lit and indoor switches off; the game's switching decides after that.
#[test]
fn a_light_switch_draws_its_lit_picture_when_the_world_says_it_is_on() {
	let mut outdoor = scene(FlatObject::of_kind(OUTDOOR_LAMP, ObjectKind::LightSwitch));
	assert_eq!(drawn(&outdoor.world).1.as_deref(), Some(OUTDOOR_LAMP_LIT));
	change(
		&mut outdoor,
		StateChange::SwitchLight {
			on: false,
		},
	);
	assert_eq!(drawn(&outdoor.world).1, None);
	let mut indoor = scene(FlatObject::of_kind(INDOOR_LAMP, ObjectKind::LightSwitch));
	assert_eq!(drawn(&indoor.world).1, None);
	change(
		&mut indoor,
		StateChange::SwitchLight {
			on: true,
		},
	);
	assert_eq!(drawn(&indoor.world).1.as_deref(), Some(INDOOR_LAMP_LIT));
}
