//! Rendering one shot and writing its picture and sidecar.

use std::path::Path;
use std::sync::{Arc, RwLock};
use std::time::Instant;

use pz_render_shared::ecs::SharedWorld;
use pz_render_shared::frame::{Frame, FrameStats, areas_to_load};
use pz_render_shared::output::{Picture, write_png_file};
use pz_render_shared::projection::{Camera, FollowedPosition};
use pz_render_shared::scene::{Shot, unsupported_features};
use pz_render_shared::sidecar::{RunInfo, SidecarParts, sidecar_json, sight_json, squares_json};
use pz_render_shared::types::picture_request::SeenBefore;
use pz_render_shared::view::{RenderTarget, RenderView};
use pz_render_shared::world::{
	ModelledSight, OpenDoors, WorldLoad, WorldMap, add_roof_floors_over_player,
};
use pz_render_vanilla::TileRenderer;

use crate::character_shot::CharacterRig;
use crate::options::Options;
use crate::pixel_probe;
use crate::seam_checks::{self, SeamChecks};
use crate::stock_climate;
use crate::stock_items;
use crate::stock_curtains;
use crate::stock_lights;
use crate::stock_sight;

/// What the world of this renderer leaves out whatever the scene asks (listed in every sidecar's `unsupported`).
const WORLD_GAPS: [&str; 1] = [
	"loot: floor items and container contents are not placed (random per world, items-on-surfaces.md I6), so no floor item and no container overlay (overlays.md V7) is drawn",
];

/// What happened to one shot.
pub struct ShotOutcome {
	pub shot_name: String,
	pub result: Result<RenderedShot, String>,
}

/// The numbers kept for the manifest.
pub struct RenderedShot {
	pub stats: FrameStats,
	pub unsupported: Vec<String>,
	pub checks_ok: bool,
	pub seconds: f64,
	pub seams: SeamChecks,
}

impl ShotOutcome {
	pub fn passed(&self) -> bool {
		self.result.as_ref().is_ok_and(|r| r.checks_ok)
	}

	pub fn summary(&self) -> String {
		match &self.result {
			Ok(r) => format!(
				"{}: {} sprites, {} squares, {:.2} s{}{}",
				self.shot_name,
				r.stats.sprites_drawn,
				r.stats.squares,
				r.seconds,
				if r.checks_ok {
					""
				} else {
					", a check failed"
				},
				if r.unsupported.is_empty() {
					String::new()
				} else {
					format!(", unsupported: {}", r.unsupported.len())
				},
			),
			Err(e) => format!("{}: FAILED: {e}", self.shot_name),
		}
	}
}

/// Renders a shot of a scene that draws the character through the canvas path and writes `<name>.png` and a short `<name>.json`.
pub fn render_character_shot(
	shot: &Shot,
	options: &Options,
	world: &Arc<RwLock<WorldMap>>,
	rig: &mut CharacterRig,
) -> ShotOutcome {
	let result = render_with_character(shot, options, world, rig);
	ShotOutcome {
		shot_name: shot.shot_name.clone(),
		result,
	}
}

fn render_with_character(
	shot: &Shot,
	options: &Options,
	world: &Arc<RwLock<WorldMap>>,
	rig: &mut CharacterRig,
) -> Result<RenderedShot, String> {
	let started = Instant::now();
	let drawing = shot.character_drawing().ok_or("the shot's scene draws no character")?;
	let picture = rig.picture(shot, drawing, options, world)?;
	let png_name = format!("{}.png", shot.shot_name);
	let sha = write_picture(&options.out.join(&png_name), &picture)?;
	let sidecar = serde_json::json!({
		"shot": shot.shot_name, "png": png_name, "png_sha256": sha, "character": format!("{drawing:?}"),
		"character_shown": shot.character_is_shown(), "player": shot.settings.player_position(), "run_id": options.run_id,
	});
	write_json(&options.out.join(format!("{}.json", shot.shot_name)), &sidecar)?;
	Ok(RenderedShot {
		stats: FrameStats::default(),
		unsupported: Vec::new(),
		checks_ok: true,
		seconds: started.elapsed().as_secs_f64(),
		seams: SeamChecks::none(),
	})
}

/// Renders a shot and writes `<name>.png` and `<name>.json`.
pub fn render_shot(
	shot: &Shot,
	options: &Options,
	world: &Arc<RwLock<WorldMap>>,
	view: &mut dyn RenderView,
	renderer: &TileRenderer,
) -> ShotOutcome {
	let result = render(shot, options, world, view, renderer);
	ShotOutcome {
		shot_name: shot.shot_name.clone(),
		result,
	}
}

fn render(
	shot: &Shot,
	options: &Options,
	map: &Arc<RwLock<WorldMap>>,
	view: &mut dyn RenderView,
	renderer: &TileRenderer,
) -> Result<RenderedShot, String> {
	let started = Instant::now();
	let shot = &stock_climate::with_stock_climate(shot, &options.stock_climate)?;
	let shot = &stock_lights::with_stock_switches(shot, &options.stock_lights)?;
	let shot = &stock_lights::with_stock_vertices(shot, &options.stock_vertices)?;
	let shot = &stock_items::with_stock_items(shot, &options.stock_items)?;
	let camera = camera_of(shot, options.size);
	for area in areas_to_load(shot, &camera) {
		map.write().expect("nothing else holds the world").ensure_area(area);
	}
	add_roof_floors_under_the_scene_player(shot, map);
	draw_the_stock_curtains_shut(shot, options, map)?;
	let world: SharedWorld = map.clone();
	let open_doors = options.open_doors_for(&shot.shot_name)?;
	let (frame, stats) = make_frame(shot, options, &world, view, &camera, &open_doors)?;
	pixel_probe::report(&shot.shot_name, &frame, &options.probes);
	if let Some(path) = &options.ties {
		pixel_probe::write_ties(
			&shot.shot_name,
			&frame,
			&path.join(format!("{}.tsv", shot.shot_name)),
		);
	}
	let mut picture = Picture {
		width: 0,
		height: 0,
		rgba: Vec::new(),
	};
	view.draw_frame(&frame, RenderTarget::Picture(&mut picture)).map_err(|e| e.to_string())?;
	if options.classes {
		crate::class_map::write_classes(
			&frame,
			renderer,
			&options.out.join(format!("{}.classes.png", shot.shot_name)),
		)?;
		crate::class_map::write_square_colours(
			&frame,
			&options.out.join(format!("{}.lights.json", shot.shot_name)),
		)?;
		crate::class_map::write_square_vertices(
			&frame,
			&options.out.join(format!("{}.vertices.json", shot.shot_name)),
		)?;
		crate::class_map::write_floor_lights(
			&frame,
			&options.out.join(format!("{}.floors.json", shot.shot_name)),
		)?;
	}
	let seams = seam_checks::measure(renderer, &frame, shot.settings.z)?;
	let png_name = format!("{}.png", shot.shot_name);
	let sha = write_picture(&options.out.join(&png_name), &picture)?;
	let mut unsupported = unsupported_features(shot);
	unsupported.extend(map.read().expect("nothing else holds the world").erosion_unsupported());
	unsupported.extend(WORLD_GAPS.iter().map(|gap| (*gap).to_owned()));
	let sidecar = sidecar_json(&SidecarParts {
		shot,
		camera: &camera,
		run: &run_info(options),
		png_name: &png_name,
		png_sha256: &sha,
		png_width: picture.width,
		png_height: picture.height,
		png_stddev: picture.grey_stddev(),
		unsupported: unsupported.clone(),
		objects_drawn: stats.objects_drawn,
		visibility: None,
		grab_ms: (now_ms(), now_ms()),
		seed: options.seed.text(),
	});
	let checks_ok = all_checks_hold(&sidecar, &unsupported);
	write_json(&options.out.join(format!("{}.json", shot.shot_name)), &sidecar)?;
	if shot.vis.is_some() {
		write_json(
			&options.out.join(format!("{}.sight.json", shot.shot_name)),
			&sight_json(shot, &stats.cutaway),
		)?;
	}
	let squares = view.frame_maker().with_render_world(&world, &open_doors, |render_world| {
		squares_json(shot, render_world, &stats.cutaway)
	});
	if let Some(squares) = squares {
		write_json(&options.out.join(format!("{}.squares.json", shot.shot_name)), &squares)?;
	}
	Ok(RenderedShot {
		stats,
		unsupported,
		checks_ok,
		seconds: started.elapsed().as_secs_f64(),
		seams,
	})
}

/// The scene's player stands at the scene's square from the first update: where that square is over a room with no roof floors yet, the
/// world adds them (spec cutaway.md C31), and they stay for the shots after it, as in the stock run that took the scenes in turn.
fn add_roof_floors_under_the_scene_player(
	shot: &Shot,
	map: &Arc<RwLock<WorldMap>>,
) {
	let (x, y) = shot.settings.player_position();
	let square = (x.floor() as i32, y.floor() as i32, shot.settings.z);
	let mut world = map.write().expect("nothing else holds the world");
	if let Some(floors) = add_roof_floors_over_player(&mut world, square) {
		eprintln!("{}: the player over a room adds {floors} roof floors", shot.shot_name);
	}
}

/// The curtains drawn shut for the shot before, to show as they were before the next shot's are drawn shut.
static CHANGED_CURTAINS: std::sync::Mutex<Vec<pz_render_shared::world::ChangedCurtain>> =
	std::sync::Mutex::new(Vec::new());

/// The curtains the stock's run had drawn shut in this shot are drawn shut in the world, and the ones of the shot before are shown as the map has them.
fn draw_the_stock_curtains_shut(
	shot: &Shot,
	options: &Options,
	map: &Arc<RwLock<WorldMap>>,
) -> Result<(), String> {
	if options.stock_curtains.is_empty() {
		return Ok(());
	}
	let shut = stock_curtains::shut_curtains_of(shot, &options.stock_curtains)?;
	let mut world = map.write().expect("nothing else holds the world");
	let mut changed = CHANGED_CURTAINS.lock().expect("one shot at a time");
	let drawn = pz_render_shared::world::draw_curtains_shut(&mut world, &shut, &mut changed);
	if drawn > 0 {
		eprintln!("{}: {drawn} curtains drawn shut as the stock's run had them", shot.shot_name);
	}
	Ok(())
}

/// The object checks only say that every scene object is in the draw list; they may fail when the sidecar names the
/// object kinds it does not draw. Every other check must be ok.
fn all_checks_hold(
	sidecar: &serde_json::Value,
	unsupported: &[String],
) -> bool {
	let objects_explained = unsupported.iter().any(|u| u.starts_with("objects:"));
	let object_checks = ["objects_placed", "objects_seen_by_client"];
	sidecar["checks"].as_array().is_some_and(|checks| {
		checks.iter().all(|c| {
			let name = c["check"].as_str().unwrap_or_default();
			c["ok"] == true || (objects_explained && object_checks.contains(&name))
		})
	})
}

/// The frame of a shot, with the sight the options choose: the model, or the flags a golden run recorded.
fn make_frame(
	shot: &Shot,
	options: &Options,
	world: &SharedWorld,
	view: &mut dyn RenderView,
	camera: &Camera,
	open_doors: &OpenDoors,
) -> Result<(Frame, FrameStats), String> {
	let maker = view.frame_maker();
	let seen_before = match stock_sight::read_seen(&options.stock_seen, &shot.shot_name)? {
		Some(list) => SeenBefore::Listed(Arc::new(list)),
		None => SeenBefore::Nothing,
	};
	let result = if let Some(run_dir) = &options.stock_sight {
		let sight = stock_sight::read(run_dir, &shot.shot_name)?;
		maker.make_for_shot_remembering(
			shot,
			camera,
			world,
			open_doors,
			Arc::new(sight),
			seen_before,
		)
	} else if !options.stock_can_see.is_empty() {
		let sight = stock_sight::read_can_see(&options.stock_can_see, &shot.shot_name)?;
		maker.make_for_shot_remembering(
			shot,
			camera,
			world,
			open_doors,
			Arc::new(sight),
			seen_before,
		)
	} else {
		maker.make_for_shot_remembering(
			shot,
			camera,
			world,
			open_doors,
			Arc::new(ModelledSight),
			seen_before,
		)
	};
	result.map_err(|e| e.to_string())
}

fn camera_of(
	shot: &Shot,
	size: (u32, u32),
) -> Camera {
	let (x, y) = shot.settings.player_position();
	let at = FollowedPosition {
		x,
		y,
		level: f64::from(shot.settings.z),
	};
	Camera::following(at, shot.settings.zoom, size.0, size.1)
}

pub fn write_picture(
	path: &Path,
	picture: &Picture,
) -> Result<String, String> {
	write_png_file(path, &picture.to_png()?)
}

fn write_json(
	path: &Path,
	value: &serde_json::Value,
) -> Result<(), String> {
	let text = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
	std::fs::write(path, text + "\n").map_err(|e| format!("cannot write {}: {e}", path.display()))
}

fn run_info(options: &Options) -> RunInfo {
	RunInfo {
		run_id: options.run_id.clone(),
		jar_sha256: crate::manifest::pinned_jar_sha256(),
	}
}

fn now_ms() -> i64 {
	std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map_or(0, |d| d.as_millis() as i64)
}
