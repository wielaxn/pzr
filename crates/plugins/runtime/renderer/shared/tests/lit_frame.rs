//! The light a frame's sprites are drawn with, on the real map (`spec/render/lighting-draw.md` LD1 to LD3, `vision-darkening.md` VD2, `lighting-sky.md`):
//! squares the player has not seen are black, the ones he has seen carry the sky light, and a fixed hour gives the night's 47. Skipped, with a note,
//! when the machine has no install.

use std::path::Path;
use std::sync::{Arc, RwLock};

use pz_core::local_config::{oracle_install, repo_root};
use pz_light::{LightArea, LightGrid, LightSurroundings};
use pz_render_shared::ecs::SharedWorld;
use pz_render_shared::frame::{Frame, WorldRect, areas_to_load};
use pz_render_shared::lighting::vision_shadow::polygon_for_view;
use pz_render_shared::lighting::{LampRules, LevelFacts, Light, SeenSquares, SpriteLight};
use pz_render_shared::projection::{Camera, FollowedPosition};
use pz_render_shared::rules::RenderRules;
use pz_render_shared::scene::{SceneFile, Shot};
use pz_render_shared::view::{FrameMaker, Lighting, ViewDescription};
use pz_render_shared::world::{
	ErosionSetup, ModelledSight, OpenDoors, RenderTables, RenderWorld, WorldLoad, WorldSeed,
	open_world,
};
use pz_world::fake::{FlatObject, FlatWorld, flat_catalog};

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
	let plain_ground =
		lights.iter().filter(|light| is_uniform(light, Light::grey(NIGHT_GROUND))).count();
	assert!(
		plain_ground > 30,
		"{plain_ground} squares keep the night's ground: the street lights and lamps light the rest"
	);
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
		flagged: None,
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

/// Columns of squares at y = 1, one per x: what lies on each level of the column.
/// 1: a pole over seen ground (levels 1 and 2 in the air); 2: the same over unseen ground; 3: a roof at level 1 and a pole head at level 2 over
/// seen ground; 4: a pole over seen ground with a roof at level 2 and a head at level 3.
const POLE_OVER_SEEN: i32 = 1;
const POLE_OVER_UNSEEN: i32 = 2;
const POLE_UNDER_A_ROOF: i32 = 3;
const POLE_NEXT_TO_A_ROOF: i32 = 4;
const COLUMN_ROW: i32 = 1;

fn column_world() -> FlatWorld {
	let catalog = flat_catalog(&[("floor_0", &["solidfloor"], &[]), ("pole_0", &[], &[])]);
	let floor = || [FlatObject::plain("floor_0")];
	let pole = || [FlatObject::plain("pole_0")];
	let mut world = FlatWorld::new(catalog);
	for (x, ground, one, two) in [
		(POLE_OVER_SEEN, floor(), pole(), pole()),
		(POLE_OVER_UNSEEN, floor(), pole(), pole()),
		(POLE_UNDER_A_ROOF, floor(), floor(), pole()),
		(POLE_NEXT_TO_A_ROOF, floor(), pole(), floor()),
	] {
		world = world
			.with_square((x, COLUMN_ROW, 0), &ground)
			.with_square((x, COLUMN_ROW, 1), &one)
			.with_square((x, COLUMN_ROW, 2), &two);
	}
	world
		.with_square((POLE_NEXT_TO_A_ROOF, COLUMN_ROW, 3), &pole())
		.with_square((POLE_OVER_SEEN, COLUMN_ROW, 3), &pole())
}

/// The facts and the light grid of levels 0 to 3 over the columns, when only the ground of the columns in `seen_ground` is in the memory.
fn lit_levels(seen_ground: &[i32]) -> Vec<(LevelFacts, LightGrid)> {
	let world = column_world();
	let tables = RenderTables::open(Path::new("/nonexistent-install"));
	let render_world = RenderWorld::new(&world, &tables);
	let mut seen = SeenSquares::default();
	for &x in seen_ground {
		seen.mark(x, COLUMN_ROW, 0);
	}
	let rules = LampRules {
		unlisted_rooms_are_dark: false,
		listed: &Default::default(),
		seed_text: "pzr",
		street_lights_are_on: false,
	};
	let area = LightArea::new((0, 0), (8, 8));
	(0..=3)
		.map(|level| {
			let facts = LevelFacts::of(&render_world, area, level, &seen, &rules, area);
			let grid = LightGrid::compute(area, &facts, Light::FULL);
			(facts, grid)
		})
		.collect()
}

/// The columns whose square on each level 0 to 3 exists and counts as seen.
fn counted_as_seen(seen_ground: &[i32]) -> Vec<Vec<i32>> {
	lit_levels(seen_ground)
		.iter()
		.map(|(facts, _)| {
			(0..8)
				.filter(|&x| facts.has_square(x, COLUMN_ROW) && facts.is_seen(x, COLUMN_ROW))
				.collect()
		})
		.collect()
}

#[test]
fn what_hangs_in_the_air_over_seen_ground_is_lit_with_the_colour_of_the_ground() {
	let levels = lit_levels(&[POLE_OVER_SEEN]);
	let ground = levels[0].1.square_light(POLE_OVER_SEEN, COLUMN_ROW);
	assert!(ground.is_some_and(|light| !light.is_black()));
	for (level, (_, grid)) in levels.iter().enumerate() {
		assert_eq!(grid.square_light(POLE_OVER_SEEN, COLUMN_ROW), ground, "level {level}");
	}
}

#[test]
fn what_hangs_in_the_air_over_seen_ground_counts_as_seen_at_every_level_up_to_a_floor() {
	let seen = counted_as_seen(&[POLE_OVER_SEEN, POLE_UNDER_A_ROOF, POLE_NEXT_TO_A_ROOF]);
	assert_eq!(seen[0], [POLE_OVER_SEEN, POLE_UNDER_A_ROOF, POLE_NEXT_TO_A_ROOF]);
	// the roof at level 1 of the third column is seen only when the sight says so; the poles at level 1 of the others are in the air
	assert_eq!(seen[1], [POLE_OVER_SEEN, POLE_NEXT_TO_A_ROOF]);
	// level 2: the pole over the seen shaft; the head over a roof stops at the roof; the roof of the fourth column has a floor of its own
	assert_eq!(seen[2], [POLE_OVER_SEEN]);
	// level 3: the pole over the seen shaft; the head over the roof of the fourth column stops at that roof
	assert_eq!(seen[3], [POLE_OVER_SEEN]);
}

#[test]
fn a_column_over_unseen_ground_stays_unseen_beside_one_over_seen_ground() {
	let seen = counted_as_seen(&[POLE_OVER_SEEN]);
	for (level, seen_there) in seen.iter().enumerate().take(4) {
		assert!(!seen_there.contains(&POLE_OVER_UNSEEN), "level {level}: nothing leaks sideways");
	}
	assert_eq!(seen[2], [POLE_OVER_SEEN]);
}

#[test]
fn a_roof_seen_by_the_sight_lets_the_head_above_it_count_as_seen() {
	let world = column_world();
	let tables = RenderTables::open(Path::new("/nonexistent-install"));
	let render_world = RenderWorld::new(&world, &tables);
	let mut seen = SeenSquares::default();
	seen.mark(POLE_UNDER_A_ROOF, COLUMN_ROW, 1);
	let rules = LampRules {
		unlisted_rooms_are_dark: false,
		listed: &Default::default(),
		seed_text: "pzr",
		street_lights_are_on: false,
	};
	let area = LightArea::new((0, 0), (8, 8));
	let level_two = LevelFacts::of(&render_world, area, 2, &seen, &rules, area);
	assert!(level_two.is_seen(POLE_UNDER_A_ROOF, COLUMN_ROW));
}

/// A world over the start place of a lit scene, the view of a character standing there, and the maker that plans it.
fn lit_view(scene: &str) -> Option<(FrameMaker, SharedWorld, ViewDescription)> {
	let install = oracle_install().ok()?;
	let path = repo_root().join("tools/oracle/screen_scenes").join(format!("{scene}.json"));
	let shot: Shot = SceneFile::from_path(&path).ok()?.shots().into_iter().next()?;
	let (x, y) = shot.settings.player_position();
	let place = FollowedPosition {
		x,
		y,
		level: f64::from(shot.settings.z),
	};
	let view = ViewDescription {
		player: 0,
		camera: place,
		facing: shot.settings.facing,
		zoom: 1.0,
		target_size: WINDOW,
		lighting: Lighting::FieldOfView,
		character_place: Some(place),
		pose_serial: 0,
		flagged: None,
	};
	let map =
		open_world(&install, &ErosionSetup::default_in(&repo_root()), WorldSeed::default()).ok()?;
	let map = Arc::new(RwLock::new(map));
	for area in view.areas_needed_for(canvas_around(&view)) {
		map.write().expect("nothing else holds the world").ensure_area(area);
	}
	let world: SharedWorld = map;
	let mut maker = FrameMaker::open(&install);
	maker.set_rules(RenderRules::FAITHFUL);
	Some((maker, world, view))
}

/// A canvas's rectangle around a view's window: a margin of 200 and 100 pixels.
fn canvas_around(view: &ViewDescription) -> WorldRect {
	let window = view.picture_area();
	WorldRect {
		left: window.left - 200,
		top: window.top - 100,
		width: window.width + 400,
		height: window.height + 200,
	}
}

#[test]
fn the_polygon_a_host_casts_for_a_view_is_the_polygon_of_the_whole_picture() {
	let Some((mut maker, world, view)) = lit_view("r_light_dark") else {
		eprintln!("skipped: no install");
		return;
	};
	let (frame, _) = maker.make(&view, &world).expect("a frame");
	let casters = maker.vision_casters().expect("the plan read what blocks the character's sight");
	let cast = polygon_for_view(&view, &casters).expect("a character in a lit view has a polygon");
	let made = frame.vision_shadow.expect("a whole picture carries the polygon");
	assert_eq!(*cast, *made, "the window's polygon of a pass is the one the exact picture has");
}

#[test]
fn a_canvas_holds_no_polygon_and_the_floors_it_would_darken_are_still_marked() {
	let Some((mut maker, world, view)) = lit_view("r_light_dark") else {
		eprintln!("skipped: no install");
		return;
	};
	let references = maker.map_of(&view, &world).references;
	let canvas =
		maker.make_canvas(&view, canvas_around(&view), &world, Some(references)).expect("a canvas");
	assert!(
		canvas.frame.vision_shadow.is_none(),
		"the host lays the polygon over the part it shows"
	);
	assert!(canvas.frame.draws.iter().any(|draw| draw.quad.light.in_vision_shadow));
}

#[test]
fn no_polygon_is_cast_for_a_view_with_no_character_or_no_light_or_another_level() {
	let Some((mut maker, world, view)) = lit_view("r_light_dark") else {
		eprintln!("skipped: no install");
		return;
	};
	maker.map_of(&view, &world);
	let casters = maker.vision_casters().expect("casters");
	let no_character = ViewDescription {
		player: pz_render_shared::view::NO_CHARACTER,
		..view
	};
	let unlit = ViewDescription {
		lighting: Lighting::Off,
		..view
	};
	let upstairs = ViewDescription {
		character_place: view.character_place.map(|place| FollowedPosition {
			level: place.level + 1.0,
			..place
		}),
		..view
	};
	assert!(polygon_for_view(&view, &casters).is_some());
	assert!(polygon_for_view(&no_character, &casters).is_none());
	assert!(polygon_for_view(&unlit, &casters).is_none());
	assert!(
		polygon_for_view(&upstairs, &casters).is_none(),
		"the casters were read on the ground floor"
	);
}
