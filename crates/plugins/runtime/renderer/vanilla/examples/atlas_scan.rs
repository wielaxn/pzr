//! Finds the views of a stretch of the map whose sprites need the largest atlas.
//!
//! `cargo run --release -p pz-render-vanilla --example atlas_scan -- [--scene NAME] [--x0 X --y0 Y --x1 X --y1 Y] [--step N] [--zoom Z] [--size WxH] [--budget full|reduced] [--compare SIDE,SIDE,..] [--top N]`
//! Makes the client's canvas (full budget) round each camera of a grid and counts the distinct sprites it draws: their number, their area,
//! how many are large (at least 512 texels on a side) and the height of the 4096 wide atlas one whole atlas of them would need.
//! Needs no GPU: the canvas is only made, not drawn.
//!
//! With `--compare` it instead draws the canvas of the first camera on the GPU once for each atlas side given (the first is the reference,
//! so give one large enough to hold every sprite) and counts the pixels in which each picture differs from the reference.

use std::collections::BTreeMap;
use std::sync::{Arc, RwLock};

use pz_core::local_config::{oracle_install, repo_root};
use pz_render_shared::ecs::SharedWorld;
use pz_render_shared::frame::{CanvasBudget, canvas_area};
use pz_render_shared::gpu::{AdapterPreference, GpuContext};
use pz_render_shared::projection::FollowedPosition;
use pz_render_shared::rules::RenderRules;
use pz_render_shared::types::canvas_textures::CanvasTextures;
use pz_render_shared::view::make_canvas_textures;
use pz_render_shared::view::{ViewDescription, ViewStart};
use pz_render_shared::world::{ErosionSetup, WorldLoad, WorldSeed, open_world};
use pz_render_vanilla::{create_frame_maker, create_painter};

const DEFAULT_SCENE: &str = "r_spawn_foliage_far";
const ATLAS_WIDTH: u32 = 4096;
const LARGE_SIDE: u32 = 512;

struct Settings {
	scene: String,
	from: (f64, f64),
	to: (f64, f64),
	step: f64,
	zoom: f64,
	size: (u32, u32),
	top: usize,
	budget: CanvasBudget,
	/// Draw the canvas of the first camera with these atlas sides and compare the pictures.
	compare: Vec<u32>,
}

struct Row {
	camera: (f64, f64),
	canvas: (i64, i64),
	draws: usize,
	distinct: usize,
	large: usize,
	texels: u64,
	rows_needed: u32,
}

fn main() {
	if let Err(message) = run(parse(std::env::args().skip(1).collect())) {
		eprintln!("atlas_scan: {message}");
		std::process::exit(2);
	}
}

fn parse(args: Vec<String>) -> Settings {
	let mut s = Settings {
		scene: DEFAULT_SCENE.to_owned(),
		from: (10600.0, 9600.0),
		to: (11000.0, 10000.0),
		step: 100.0,
		zoom: 1.0,
		size: (1920, 1080),
		top: 8,
		budget: CanvasBudget::FULL,
		compare: Vec::new(),
	};
	let mut rest = args.iter();
	while let Some(flag) = rest.next() {
		let value = rest.next().expect("every flag takes a value");
		let number = || value.parse::<f64>().expect("a number");
		match flag.as_str() {
			"--scene" => s.scene = value.clone(),
			"--x0" => s.from.0 = number(),
			"--y0" => s.from.1 = number(),
			"--x1" => s.to.0 = number(),
			"--y1" => s.to.1 = number(),
			"--step" => s.step = number(),
			"--zoom" => s.zoom = number(),
			"--budget" => {
				s.budget = if value == "reduced" {
					CanvasBudget::REDUCED
				} else {
					CanvasBudget::FULL
				}
			}
			"--compare" => {
				s.compare = value.split(',').map(|n| n.parse().expect("a number")).collect();
			}
			"--top" => s.top = value.parse().expect("a number"),
			"--size" => {
				let (w, h) = value.split_once('x').expect("WxH");
				s.size = (w.parse().expect("width"), h.parse().expect("height"));
			}
			other => panic!("unknown option {other}"),
		}
	}
	s
}

fn run(settings: Settings) -> Result<(), String> {
	let install = oracle_install().map_err(|e| e.to_string())?;
	let scene = repo_root().join(format!("tools/oracle/screen_scenes/{}.json", settings.scene));
	let start = ViewStart::from_scene_file(&scene, None)?;
	let rules = RenderRules::for_profile::<&str>("faithful", &[]).map_err(|e| e.to_string())?;
	let mut frames = create_frame_maker(&install);
	frames.set_rules(rules);
	frames.set_canvas_budget(settings.budget);
	let map = open_world(&install, &ErosionSetup::default_in(&repo_root()), WorldSeed::default())
		.map_err(|e| e.to_string())?;
	let map = Arc::new(RwLock::new(map));
	let shared: SharedWorld = map.clone();
	if !settings.compare.is_empty() {
		return compare_atlases(&settings, &install, &start, &map);
	}
	let mut rows = Vec::new();
	let mut y = settings.from.1;
	while y <= settings.to.1 {
		let mut x = settings.from.0;
		while x <= settings.to.0 {
			let view = ViewDescription {
				player: 0,
				camera: FollowedPosition {
					x,
					y,
					level: start.camera.level,
				},
				facing: start.facing,
				zoom: settings.zoom,
				target_size: settings.size,
				lighting: start.lighting,
				character_place: None,
				pose_serial: 0,
				flagged: None,
			};
			let area = canvas_area(&view.picture_area(), &settings.budget);
			for chunk in view.areas_needed_for(area) {
				map.write().expect("the only holder").ensure_area(chunk);
			}
			frames.restart_atlas();
			match frames.make_canvas(&view, area, &shared, None) {
				Ok(made) => {
					let row = measure(&made.map, (x, y), area);
					println!(
						"({x:.0}, {y:.0}) canvas {}x{}: {} draws, {} distinct, {} large, {:.1} Mtexels, {} rows at {ATLAS_WIDTH}",
						row.canvas.0,
						row.canvas.1,
						row.draws,
						row.distinct,
						row.large,
						row.texels as f64 / 1e6,
						row.rows_needed
					);
					rows.push(row);
				}
				Err(error) => println!("({x:.0}, {y:.0}) failed: {error}"),
			}
			x += settings.step;
		}
		y += settings.step;
	}
	rows.sort_by_key(|r| std::cmp::Reverse(r.rows_needed));
	println!("worst {}:", settings.top);
	for row in rows.iter().take(settings.top) {
		println!(
			"  camera ({:.0}, {:.0}): {} rows needed, {} distinct, {} large",
			row.camera.0, row.camera.1, row.rows_needed, row.distinct, row.large
		);
	}
	Ok(())
}

/// Draws the canvas round the first camera with an atlas of each side and compares the pictures with the first.
fn compare_atlases(
	settings: &Settings,
	install: &std::path::Path,
	start: &ViewStart,
	map: &Arc<RwLock<pz_render_shared::world::WorldMap>>,
) -> Result<(), String> {
	let world: SharedWorld = map.clone();
	let context = GpuContext::open(AdapterPreference::Automatic).map_err(|e| e.to_string())?;
	let rules = RenderRules::for_profile::<&str>("faithful", &[]).map_err(|e| e.to_string())?;
	let view = ViewDescription {
		player: 0,
		camera: FollowedPosition {
			x: settings.from.0,
			y: settings.from.1,
			level: start.camera.level,
		},
		facing: start.facing,
		zoom: settings.zoom,
		target_size: settings.size,
		lighting: start.lighting,
		character_place: None,
		pose_serial: 0,
		flagged: None,
	};
	let area = canvas_area(&view.picture_area(), &settings.budget);
	for chunk in view.areas_needed_for(area) {
		map.write().expect("the only holder").ensure_area(chunk);
	}
	let mut reference: Option<Vec<u8>> = None;
	for &side in &settings.compare {
		let mut frames = create_frame_maker(install);
		frames.set_rules(rules);
		frames.set_canvas_budget(CanvasBudget {
			atlas_side: side,
			..settings.budget
		});
		let painter = create_painter(&context);
		let mapped = frames.make_canvas(&view, area, &world, None).map_err(|e| e.to_string())?;
		let frame = &mapped.frame;
		let (texture, depth) =
			make_canvas_textures(&context.device, (area.width as u32, area.height as u32));
		painter
			.paint(
				frame,
				CanvasTextures {
					colour: &texture,
					depth: &depth,
				},
			)
			.map_err(|e| e.to_string())?;
		let picture = context
			.read_texture_rgba(&texture, (area.width as u32, area.height as u32))
			.map_err(|e| e.to_string())?;
		let differing = reference.as_ref().map(|first| {
			first.chunks(4).zip(picture.rgba.chunks(4)).filter(|(a, b)| a != b).count()
		});
		println!(
			"atlas side {side}: {} draws, persistent atlas {}, {} later atlases{}",
			frame.draws.len(),
			if frame.atlas_delta.is_some() {
				"used"
			} else {
				"not used"
			},
			frame.later_atlases.len(),
			differing.map_or(" (reference)".to_owned(), |n| format!(
				", {n} pixels differ from the reference"
			)),
		);
		if reference.is_none() {
			reference = Some(picture.rgba);
		}
	}
	Ok(())
}

fn measure(
	map: &pz_render_shared::frame::PictureMap,
	camera: (f64, f64),
	area: pz_render_shared::frame::WorldRect,
) -> Row {
	let mut sizes: BTreeMap<&str, (u32, u32)> = BTreeMap::new();
	for placement in &map.placements {
		sizes.insert(&placement.image.name, (placement.image.width, placement.image.height));
	}
	let large = sizes.values().filter(|&&(w, h)| w >= LARGE_SIDE || h >= LARGE_SIDE).count();
	let texels = sizes.values().map(|&(w, h)| u64::from(w + 2) * u64::from(h + 2)).sum();
	let sizes: Vec<(u32, u32)> = sizes.into_values().collect();
	Row {
		camera,
		canvas: (area.width, area.height),
		draws: map.placements.len(),
		distinct: sizes.len(),
		large,
		texels,
		rows_needed: shelf_rows(&sizes),
	}
}

/// The height the sprites need in rows of an atlas 4096 wide, tallest first.
fn shelf_rows(sizes: &[(u32, u32)]) -> u32 {
	let mut heights: Vec<(u32, u32)> = sizes.to_vec();
	heights.sort_by_key(|&(_, h)| std::cmp::Reverse(h));
	let (mut x, mut y, mut row) = (1, 1, 0);
	for (w, h) in heights {
		if x + w + 1 > ATLAS_WIDTH {
			x = 1;
			y += row + 2;
			row = 0;
		}
		x += w + 2;
		row = row.max(h);
	}
	y + row + 1
}
