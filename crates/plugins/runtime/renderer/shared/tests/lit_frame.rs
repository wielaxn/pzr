//! The light a frame's sprites are drawn with, on the real map (`spec/render/lighting-draw.md` LD1 to LD3, `vision-darkening.md` VD2, `lighting-sky.md`):
//! squares the player has not seen are black, the ones he has seen carry the sky light, and a fixed hour gives the night's 47. Skipped, with a note,
//! when the machine has no install.

use std::sync::{Arc, RwLock};

use pz_core::local_config::{oracle_install, repo_root};
use pz_render_shared::ecs::SharedWorld;
use pz_render_shared::frame::{Frame, areas_to_load};
use pz_render_shared::lighting::{Light, SpriteLight};
use pz_render_shared::projection::{Camera, FollowedPosition};
use pz_render_shared::rules::RenderRules;
use pz_render_shared::scene::{SceneFile, Shot};
use pz_render_shared::view::{FrameMaker, Lighting, ViewDescription};
use pz_render_shared::world::{
	ErosionSetup, ModelledSight, OpenDoors, WorldLoad, WorldSeed, open_world,
};

const WINDOW: (u32, u32) = (1280, 720);
/// The grey of a square in the dark of night: 255 times twice the ambient floor of the moon and the night colour (`lighting-sky.md` LS11).
const NIGHT_GROUND: u8 = 47;

fn frame_of(
	scene: &str,
	rules: RenderRules,
) -> Option<Frame> {
	let install = oracle_install().ok()?;
	let path = repo_root().join("tools/oracle/screen_scenes").join(format!("{scene}.json"));
	let shot: Shot = SceneFile::from_path(&path).ok()?.shots().into_iter().next()?;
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
	for area in areas_to_load(&shot, &camera) {
		map.write().expect("nothing else holds the world").ensure_area(area);
	}
	let world: SharedWorld = map;
	let mut maker = FrameMaker::open(&install);
	maker.set_rules(rules);
	let (frame, _) = maker
		.make_for_shot(&shot, &camera, &world, &OpenDoors::new(), Arc::new(ModelledSight))
		.ok()?;
	Some(frame)
}

/// The lights of the sprites that are not a lamp's glow.
fn lights(frame: &Frame) -> Vec<SpriteLight> {
	frame.draws.iter().filter(|draw| !draw.lamp_glow).map(|draw| draw.quad.light).collect()
}

fn is_uniform(
	light: &SpriteLight,
	colour: Light,
) -> bool {
	light.corners.iter().all(|corner| *corner == colour)
}

#[test]
fn what_the_player_has_not_seen_is_black_and_what_he_has_seen_is_lit() {
	let Some(frame) = frame_of("r_light_dark", RenderRules::FAITHFUL) else {
		eprintln!("skipped: no install");
		return;
	};
	let lights = lights(&frame);
	let lit = lights.iter().filter(|light| is_uniform(light, Light::FULL)).count();
	let dark = lights.iter().filter(|light| light.is_black()).count();
	let between = lights.len() - lit - dark;
	eprintln!("{} sprites: {lit} at full strength, {dark} black, {between} between", lights.len());
	assert!(lit > 150, "the seen squares are lit by the noon sky");
	assert!(dark > 150, "the squares behind the player are black");
	assert!(between > 20, "the edge of what he has seen and the floors beside it shade between");
}

#[test]
fn the_dark_of_night_lights_the_seen_squares_with_47_and_a_lamp_lights_more() {
	// without the wall nudge of Q295, which makes two corners of a wall 4.5 percent brighter than the ground
	let night = RenderRules {
		fixed_hour_hundredths: Some(0),
		walls_nudge_their_corners: false,
		..RenderRules::FAITHFUL
	};
	let Some(frame) = frame_of("r_light_dark", night) else {
		eprintln!("skipped: no install");
		return;
	};
	let lights = lights(&frame);
	let brightest = lights.iter().flat_map(|light| light.corners).map(|corner| corner.red).max();
	assert!(
		brightest.is_some_and(|red| red >= NIGHT_GROUND),
		"the wall lamps of the scene may be lighter than the night's ground, nothing is darker"
	);
	let plain_ground = lights.iter().filter(|light| is_uniform(light, Light::grey(NIGHT_GROUND))).count();
	assert!(plain_ground > 30, "{plain_ground} squares keep the night's ground: the street lights and lamps light the rest");
}

#[test]
fn a_scene_with_the_lighting_off_is_lit_all_over() {
	let Some(frame) = frame_of("r_doorway", RenderRules::FAITHFUL) else {
		eprintln!("skipped: no install");
		return;
	};
	assert!(
		lights(&frame)
			.iter()
			.all(|light| light.corners == SpriteLight::FULL.corners && !light.in_vision_shadow)
	);
	assert!(frame.vision_shadow.is_none(), "the scene switches the vision polygon off");
}

#[test]
fn the_floors_of_the_players_level_are_marked_for_the_vision_polygon_and_nothing_else_is() {
	let Some(frame) = frame_of("r_light_dark", RenderRules::FAITHFUL) else {
		eprintln!("skipped: no install");
		return;
	};
	assert!(
		frame.vision_shadow.is_some(),
		"the polygon is made when the scene does not switch it off"
	);
	assert!(frame.draws.iter().any(|draw| draw.quad.light.in_vision_shadow));
	assert!(
		frame.draws.iter().filter(|draw| draw.quad.light.in_vision_shadow).all(|draw| draw
			.quad
			.light
			.role
			== pz_render_shared::lighting::LightRole::Floor)
	);
}

#[test]
fn the_floors_at_the_edge_of_the_seen_region_are_shaded_by_their_vertices() {
	let Some(frame) = frame_of("r_light_dark", RenderRules::FAITHFUL) else {
		eprintln!("skipped: no install");
		return;
	};
	let shaded_floors = lights(&frame)
		.iter()
		.filter(|light| light.corners.iter().any(|corner| *corner != light.corners[0]))
		.count();
	assert!(
		shaded_floors > 10,
		"the squares at the edge of the seen region have floors lit unevenly"
	);
}

/// The first picture a client makes of the start place (`make`, the squares kept from picture to picture, the player's memory empty): the same
/// squares are lit and dark as in the harness's picture of the scene, within a few sprites of the cone's edge.
#[test]
fn the_clients_first_picture_lights_the_same_squares_as_the_harness_picture() {
	let Some(harness) = frame_of("r_light_dark", RenderRules::FAITHFUL) else {
		eprintln!("skipped: no install");
		return;
	};
	let install = oracle_install().expect("the install, as the harness frame found it");
	let path = repo_root().join("tools/oracle/screen_scenes/r_light_dark.json");
	let shot = SceneFile::from_path(&path).expect("the scene").shots().remove(0);
	let (x, y) = shot.settings.player_position();
	let view = ViewDescription {
		player: 0,
		camera: FollowedPosition {
			x,
			y,
			level: f64::from(shot.settings.z),
		},
		facing: shot.settings.facing,
		zoom: shot.settings.zoom,
		target_size: WINDOW,
		lighting: Lighting::FieldOfView,
		character_place: None,
		pose_serial: 0,
	};
	let map = open_world(&install, &ErosionSetup::default_in(&repo_root()), WorldSeed::default())
		.expect("the world");
	let map = Arc::new(RwLock::new(map));
	for area in view.areas_needed() {
		map.write().expect("nothing else holds the world").ensure_area(area);
	}
	let world: SharedWorld = map;
	let mut maker = FrameMaker::open(&install);
	maker.set_rules(RenderRules::FAITHFUL);
	let (frame, _) = maker.make(&view, &world).expect("a picture");
	let (client, harness) = (lights(&frame), lights(&harness));
	let share_black = |lights: &[SpriteLight]| {
		lights.iter().filter(|light| light.is_black()).count() as f64 / lights.len() as f64
	};
	let share_full = |lights: &[SpriteLight]| {
		lights.iter().filter(|light| is_uniform(light, Light::FULL)).count() as f64
			/ lights.len() as f64
	};
	eprintln!(
		"black {:.3} / {:.3}, full {:.3} / {:.3} (client / harness)",
		share_black(&client),
		share_black(&harness),
		share_full(&client),
		share_full(&harness)
	);
	assert!(
		(share_black(&client) - share_black(&harness)).abs() < 0.02,
		"the dark squares of the client and of the harness"
	);
	assert!(
		(share_full(&client) - share_full(&harness)).abs() < 0.02,
		"the lit squares of the client and of the harness"
	);
	assert!(share_full(&client) > 0.2 && share_black(&client) > 0.2);
}
