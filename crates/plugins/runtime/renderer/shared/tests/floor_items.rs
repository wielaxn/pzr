//! Floor items in a picture of the real map (spec items-on-surfaces I1 to I4): an item of the scene lies at its place on its square, a square that is not
//! drawn keeps its items undrawn, and the pictures of a scene without items are those of the scene file alone.

use std::sync::{Arc, RwLock};

use pz_core::local_config::{oracle_install, repo_root};
use pz_render_shared::ecs::SharedWorld;
use pz_render_shared::floor_items::{FloorItem, floor_item_name};
use pz_render_shared::frame::{Frame, areas_to_load};
use pz_render_shared::projection::{Camera, FollowedPosition};
use pz_render_shared::scene::{SceneFile, Shot};
use pz_render_shared::view::FrameMaker;
use pz_render_shared::world::{
	ErosionSetup, ModelledSight, OpenDoors, WorldLoad, WorldSeed, open_world,
};

const SCENE_WITH_A_NEWSPAPER: &str = r#"{"x": 10690, "y": 9377, "z": 0, "player": "hidden",
	"objects": [{"kind": "item", "x": 10690, "y": 9377, "arg": "Base.Newspaper_New@0.5,0.5,0,315"}]}"#;
const SCENE_WITHOUT: &str = r#"{"x": 10690, "y": 9377, "z": 0, "player": "hidden"}"#;
/// The window of the stock scenes.
const WINDOW: (u32, u32) = (1280, 720);

fn frame_of(
	maker: &mut FrameMaker,
	shot: &Shot,
	world: &SharedWorld,
) -> Frame {
	let (x, y) = shot.settings.player_position();
	let camera = Camera::following(
		FollowedPosition {
			x,
			y,
			level: f64::from(shot.settings.z),
		},
		shot.settings.zoom,
		WINDOW.0,
		WINDOW.1,
	);
	maker
		.make_for_shot(shot, &camera, world, &OpenDoors::new(), Arc::new(ModelledSight))
		.expect("a frame")
		.0
}

fn world_for(shot: &Shot) -> Option<SharedWorld> {
	let install = oracle_install().ok()?;
	let (x, y) = shot.settings.player_position();
	let camera = Camera::following(
		FollowedPosition {
			x,
			y,
			level: f64::from(shot.settings.z),
		},
		shot.settings.zoom,
		WINDOW.0,
		WINDOW.1,
	);
	let map =
		open_world(&install, &ErosionSetup::default_in(&repo_root()), WorldSeed::default()).ok()?;
	let map = Arc::new(RwLock::new(map));
	for area in areas_to_load(shot, &camera) {
		map.write().expect("nothing else holds the world").ensure_area(area);
	}
	Some(map)
}

fn shot_of(text: &str) -> Shot {
	SceneFile::parse(text, "floor_items").expect("a scene").shots().remove(0)
}

#[test]
fn an_item_of_the_scene_adds_one_picture_on_its_square_and_nothing_else_changes() {
	let Ok(install) = oracle_install() else {
		eprintln!("skipped: no install");
		return;
	};
	let (with, without) = (shot_of(SCENE_WITH_A_NEWSPAPER), shot_of(SCENE_WITHOUT));
	let Some(world) = world_for(&with) else {
		eprintln!("skipped: no world");
		return;
	};
	let mut maker = FrameMaker::open(&install);
	let bare = frame_of(&mut maker, &without, &world);
	let with_item = frame_of(&mut maker, &with, &world);
	assert_eq!(with_item.draws.len(), bare.draws.len() + 1, "one picture for the newspaper");
	// the pictures that were there stay, in order, and the new one is the last of its square: it is in the late pass
	let new_ones: Vec<_> =
		with_item.draws.iter().filter(|draw| !bare.draws.contains(draw)).collect();
	assert_eq!(new_ones.len(), 1);
	assert!(new_ones[0].late_pass, "a floor item is painted in the late pass of its square");
	// the picture lies on the middle of the square: the player's own square is at the middle of the window (spec projection C1)
	let rect = new_ones[0].quad.rect;
	let (centre_x, centre_y) = (rect.left + rect.width / 2.0, rect.top + rect.height / 2.0);
	assert!((centre_x - 640.0).abs() <= 24.0, "centre column {centre_x}");
	assert!((centre_y - 416.0).abs() <= 24.0, "centre row {centre_y}");
}

#[test]
fn an_item_on_a_square_that_is_not_in_the_picture_is_not_drawn() {
	let Ok(install) = oracle_install() else {
		eprintln!("skipped: no install");
		return;
	};
	let without = shot_of(SCENE_WITHOUT);
	let Some(world) = world_for(&without) else {
		eprintln!("skipped: no world");
		return;
	};
	let mut maker = FrameMaker::open(&install);
	let bare = frame_of(&mut maker, &without, &world);
	maker.set_floor_items(Arc::new(vec![FloorItem {
		square: (10690 + 500, 9377, 0),
		full_type: "Base.Newspaper_New".to_owned(),
		offset: (0.5, 0.5),
		height: 0.0,
		turn_degrees: 0.0,
		highlight: None,
	}]));
	let far = frame_of(&mut maker, &without, &world);
	assert_eq!(far.draws.len(), bare.draws.len());
}

#[test]
fn items_given_by_the_host_are_drawn_like_the_scenes() {
	let Ok(install) = oracle_install() else {
		eprintln!("skipped: no install");
		return;
	};
	let without = shot_of(SCENE_WITHOUT);
	let Some(world) = world_for(&without) else {
		eprintln!("skipped: no world");
		return;
	};
	let mut maker = FrameMaker::open(&install);
	let bare = frame_of(&mut maker, &without, &world);
	let item = FloorItem {
		square: (10690, 9377, 0),
		full_type: "Base.Newspaper_New".to_owned(),
		offset: (0.5, 0.5),
		height: 0.0,
		turn_degrees: 315.0,
		highlight: None,
	};
	maker.set_floor_items(Arc::new(vec![item.clone()]));
	let lying = frame_of(&mut maker, &without, &world);
	assert_eq!(lying.draws.len(), bare.draws.len() + 1);
	let scene = frame_of(&mut maker, &shot_of(SCENE_WITH_A_NEWSPAPER), &world);
	assert_eq!(
		scene.draws.len(),
		bare.draws.len() + 2,
		"the host's item and the scene's item are both drawn"
	);
	assert!(floor_item_name(&item).starts_with("floor_item:Base.Newspaper_New:"));
}
