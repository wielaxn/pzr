//! Times the light on the real map: the grids of a picture (`SquareLights::of_picture`) standing, with the chunk facts cold and warm, and walking; and
//! the frames of a held walk at 60 a second with the lighting on at `lightFPS` 15 and 60 and with it off.
//!
//! `cargo run --release -p pz-render-shared --example light_bench -- [--scene NAME] [--size WxH] [--steps N]`
//! Prints milliseconds per recompute, the squares the grids hold, and the frame time and the light's laps per frame.

use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};

use pz_core::local_config::{oracle_install, repo_root};
use pz_light::{Light, LightArea};
use pz_render_shared::ecs::SharedWorld;
use pz_render_shared::frame::tiles_in_window;
use pz_render_shared::lighting::SeenSquares;
use pz_render_shared::projection::{Camera, FollowedPosition, screen_units_to_world};
use pz_render_shared::rules::RenderRules;
use pz_render_shared::view::{FrameMaker, Lighting, ViewDescription, ViewStart};
use pz_render_shared::world::{
	ErosionSetup, RenderTables, RenderWorld, SquareFactsCache, WorldLoad, WorldMap, WorldSeed,
	open_world,
};

const DEFAULT_SCENE: &str = "r_light_dark";
const DEFAULT_SIZE: (u32, u32) = (1280, 720);
const DEFAULT_STEPS: usize = 240;
/// A frame of the held walk: 60 a second, the camera moving a tenth of a square.
const FRAME: Duration = Duration::from_micros(16_667);
const WALK_PER_FRAME_SQUARES: f64 = 0.1;

fn ms(duration: Duration) -> f64 {
	duration.as_secs_f64() * 1000.0
}

fn bounding_area(
	camera: &Camera,
	level: i32,
) -> LightArea {
	let tiles = tiles_in_window(&camera.world_picture(), level);
	let (mut low, mut high) = ((i32::MAX, i32::MAX), (i32::MIN, i32::MIN));
	for (x, y, _) in tiles {
		low = (low.0.min(x), low.1.min(y));
		high = (high.0.max(x + 1), high.1.max(y + 1));
	}
	LightArea::new(low, high)
}

fn load(
	map: &Arc<RwLock<WorldMap>>,
	view: &ViewDescription,
) {
	for area in view.areas_needed() {
		map.write().expect("the only holder").ensure_area(area);
	}
}

fn view_at(
	camera: FollowedPosition,
	start: &ViewStart,
	size: (u32, u32),
	lighting: Lighting,
) -> ViewDescription {
	ViewDescription {
		player: 0,
		camera,
		facing: start.facing,
		zoom: 1.0,
		target_size: size,
		lighting,
		character_place: None,
		pose_serial: 0,
		flagged: None,
	}
}

/// The cost of one polygon: what blocks sight over the window's squares, the triangles, and the mask at half the window's size.
fn polygon_cost(
	map: &Arc<RwLock<WorldMap>>,
	tables: &RenderTables,
	cache: &SquareFactsCache,
	start: &ViewStart,
	window: (u32, u32),
	level: i32,
) {
	use pz_render_shared::lighting::vision_shadow::{
		ALPHA_PER_OPACITY_STEP, Cone, DEFAULT_VIEW_CONE_OPACITY, ShadowCasters, VisionShadow,
		shadow_triangles,
	};
	let view = view_at(start.camera, start, window, Lighting::FieldOfView);
	load(map, &view);
	let camera = view.projection_camera();
	let squares = bounding_area(&camera, level).grown(2);
	let area = pz_world::SquareArea::new(squares.low, squares.high);
	let player = (start.camera.x, start.camera.y);
	let cone = Cone {
		axis: (0.0, 1.0),
		cosine_threshold: 0.5,
	};
	let mut read = Vec::new();
	let mut cast = Vec::new();
	let mut raster = Vec::new();
	let mut triangles_count = 0;
	for _ in 0..50 {
		let guard = map.read().expect("the only holder");
		let render_world = RenderWorld::new(&*guard, tables).with_facts_cache(cache);
		let started = Instant::now();
		let casters = ShadowCasters::read(&render_world, area, level);
		read.push(started.elapsed());
		let started = Instant::now();
		let triangles = shadow_triangles(player, &casters, cone);
		cast.push(started.elapsed());
		triangles_count = triangles.len();
		let started = Instant::now();
		let shadow = VisionShadow::draw(
			&triangles,
			&camera,
			level,
			window,
			1.0,
			ALPHA_PER_OPACITY_STEP * DEFAULT_VIEW_CONE_OPACITY,
		);
		raster.push(started.elapsed());
		std::hint::black_box(shadow);
	}
	let mean =
		|durations: &[Duration]| ms(durations.iter().sum::<Duration>()) / durations.len() as f64;
	println!(
		"vision polygon at {}x{}: sight blockers {:.2} ms, triangles ({triangles_count}) {:.2} ms, mask {:.2} ms (mean of 50)",
		window.0,
		window.1,
		mean(&read),
		mean(&cast),
		mean(&raster)
	);
}

fn main() {
	let args: Vec<String> = std::env::args().skip(1).collect();
	let value = |flag: &str| args.iter().position(|a| a == flag).map(|i| args[i + 1].clone());
	let scene = value("--scene").unwrap_or_else(|| DEFAULT_SCENE.to_owned());
	let steps: usize = value("--steps").map_or(DEFAULT_STEPS, |v| v.parse().expect("a number"));
	let size = value("--size").map_or(DEFAULT_SIZE, |v| {
		let (w, h) = v.split_once('x').expect("WxH");
		(w.parse().expect("width"), h.parse().expect("height"))
	});
	let install = oracle_install().expect("the install in .local/config.toml");
	let start = ViewStart::from_scene_file(
		&repo_root().join(format!("tools/oracle/screen_scenes/{scene}.json")),
		None,
	)
	.expect("the scene");
	let map = open_world(&install, &ErosionSetup::default_in(&repo_root()), WorldSeed::default())
		.expect("the world");
	let map: Arc<RwLock<WorldMap>> = Arc::new(RwLock::new(map));
	let world: SharedWorld = map.clone();
	let view = view_at(start.camera, &start, size, Lighting::FieldOfView);
	load(&map, &view);

	// the grids alone
	let tables = RenderTables::open(&install);
	let cache = SquareFactsCache::default();
	let camera = view.projection_camera();
	let level = start.camera.level as i32;
	let area = bounding_area(&camera, level);
	let seen = SeenSquares::default();
	let recompute = |camera: &Camera| {
		let guard = map.read().expect("the only holder");
		let render_world = RenderWorld::new(&*guard, &tables).with_facts_cache(&cache);
		let started = Instant::now();
		let lights = pz_render_shared::lighting::SquareLights::of_picture(
			&render_world,
			&[(level, bounding_area(camera, level))],
			pz_render_shared::lighting::sky::SkyColours {
				ground: Light::FULL,
				ambient: Light::FULL,
				street_lights_are_on: false,
			},
			seen.clone(),
			true,
			pz_render_shared::lighting::SwitchRules {
				listed: &Default::default(),
				unlisted_rooms_are_dark: false,
			},
			&Default::default(),
		);
		(started.elapsed(), lights)
	};
	let (cold, _) = recompute(&camera);
	let warm: Vec<Duration> = (0..50).map(|_| recompute(&camera).0).collect();
	let mut walking = Vec::new();
	let mut moved = start.camera;
	for _ in 0..50 {
		moved.x += 1.0;
		moved.y += 1.0;
		let step_view = view_at(moved, &start, size, Lighting::FieldOfView);
		load(&map, &step_view);
		walking.push(recompute(&step_view.projection_camera()).0);
	}
	let mean =
		|durations: &[Duration]| ms(durations.iter().sum::<Duration>()) / durations.len() as f64;
	println!(
		"grids of {} by {} squares ({} squares, level {level}) at {}x{}:",
		area.width(),
		area.height(),
		area.square_count(),
		size.0,
		size.1
	);
	println!("  recompute, chunk facts cold: {:.2} ms", ms(cold));
	println!("  recompute, chunk facts kept, standing: {:.2} ms (mean of 50)", mean(&warm));
	println!(
		"  recompute, walking one square along the diagonal each time: {:.2} ms (mean of 50)",
		mean(&walking)
	);

	// the vision polygon of a window, as a step of the player makes it (VD7)
	for window in [(1280u32, 720u32), (1920, 1080)] {
		polygon_cost(&map, &tables, &cache, &start, window, level);
	}

	// the frames of a held walk
	for (label, lighting, fps) in [
		("lighting off", Lighting::Off, 15),
		("lighting on, lightFPS 15", Lighting::FieldOfView, 15),
		("lighting on, lightFPS 60", Lighting::FieldOfView, 60),
	] {
		let mut maker = FrameMaker::open(&install);
		maker.set_rules(RenderRules::FAITHFUL);
		maker.set_light_fps(fps);
		let mut position = start.camera;
		let (mut totals, mut seen_laps, mut light_laps, mut recomputes) =
			(Vec::new(), Duration::ZERO, Duration::ZERO, 0);
		for step in 0..steps {
			let frame_started = Instant::now();
			let sign = if step < steps / 2 {
				1.0
			} else {
				-1.0
			};
			let (dx, dy) = screen_units_to_world(sign * WALK_PER_FRAME_SQUARES * 64.0, 0.0);
			position = FollowedPosition {
				x: position.x + dx,
				y: position.y + dy,
				level: position.level,
			};
			let frame_view = view_at(position, &start, size, lighting);
			load(&map, &frame_view);
			let picture = maker.map_of(&frame_view, &world);
			let lap = |name: &str| {
				picture
					.phases
					.iter()
					.find(|lap| lap.name == name)
					.map_or(Duration::ZERO, |lap| lap.duration)
			};
			if step >= 10 {
				totals.push(frame_started.elapsed());
				seen_laps += lap("remember seen squares");
				light_laps += lap("light squares");
				recomputes += usize::from(lap("light squares") > Duration::from_micros(500));
			}
			if let Some(rest) = FRAME.checked_sub(frame_started.elapsed()) {
				std::thread::sleep(rest);
			}
		}
		let work: Vec<Duration> = totals;
		let frames = work.len() as f64;
		let mut sorted = work.clone();
		sorted.sort();
		println!(
			"{label}: frame work mean {:.2} ms, p95 {:.2} ms; per frame: remember seen squares {:.2} ms, light squares {:.2} ms; {recomputes} grid renewals in {} frames",
			mean(&work),
			ms(sorted[(sorted.len() as f64 * 0.95) as usize]),
			ms(seen_laps) / frames,
			ms(light_laps) / frames,
			work.len()
		);
	}
}
