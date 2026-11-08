//! Reading never loads: a picture of an area the world has not made draws nothing and does not panic
//! (`docs/design/world.md` section 5, step W4), and a square that is loaded is drawn.

use std::path::Path;
use std::sync::{Arc, RwLock};

use pz_render_shared::ecs::SharedWorld;
use pz_render_shared::frame::areas_to_load;
use pz_render_shared::projection::{Camera, FollowedPosition};
use pz_render_shared::scene::SceneFile;
use pz_render_shared::view::FrameMaker;
use pz_render_shared::world::{ModelledSight, OpenDoors, RenderTables, RenderWorld};
use pz_world::FlatWorld;
use pz_world::fake::{FlatObject, flat_catalog};

const SCENE: &str = r#"{"x": 100, "y": 200, "z": 0, "zoom": 1.0}"#;

#[test]
fn a_picture_of_an_unloaded_area_has_no_squares_and_no_sprites() {
	let shot = SceneFile::parse(SCENE, "unloaded").unwrap().shots().remove(0);
	let camera = Camera::following(
		FollowedPosition {
			x: 100.5,
			y: 200.5,
			level: 0.0,
		},
		1.0,
		640,
		360,
	);
	let world: SharedWorld =
		Arc::new(RwLock::new(FlatWorld::new(flat_catalog(&[("grass_0", &[], &[])]))));
	let mut maker = FrameMaker::open(Path::new("/nonexistent-install"));
	let (frame, stats) = maker
		.make_for_shot(&shot, &camera, &world, &OpenDoors::default(), Arc::new(ModelledSight))
		.unwrap();
	assert_eq!(stats.squares, 0);
	assert!(frame.draws.is_empty());
	maker.with_render_world(&world, &OpenDoors::default(), |render_world| {
		assert!(render_world.square_at(100, 200, 0).is_none());
	});
}

#[test]
fn the_picture_asks_for_the_chunks_it_reads_in_one_fixed_order() {
	let shot = SceneFile::parse(SCENE, "order").unwrap().shots().remove(0);
	let camera = Camera::following(
		FollowedPosition {
			x: 100.5,
			y: 200.5,
			level: 0.0,
		},
		1.0,
		640,
		360,
	);
	let areas = areas_to_load(&shot, &camera);
	assert!(!areas.is_empty());
	let rows: Vec<(i32, i32)> = areas.iter().map(|a| (a.low.1, a.low.0)).collect();
	let mut sorted = rows.clone();
	sorted.sort();
	sorted.dedup();
	assert_eq!(rows, sorted, "one area per chunk, ascending by row then column");
	assert!(areas.iter().any(|a| a.contains(100, 200)), "the player's own chunk is asked for");
}

#[test]
fn a_loaded_square_is_read_with_its_sprites() {
	let world = FlatWorld::new(flat_catalog(&[("grass_0", &[], &[])]))
		.with_square((100, 200, 0), &[FlatObject::plain("grass_0")]);
	let tables = RenderTables::open(Path::new("/nonexistent-install"));
	let render_world = RenderWorld::new(&world, &tables);
	let square = render_world.square_at(100, 200, 0).expect("the square exists");
	assert_eq!(square.sprite_names(), ["grass_0"]);
}
