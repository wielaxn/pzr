//! Checks the scrolling picture: along a camera path, a picture shown from a cached canvas must equal the exact picture of the same
//! camera wherever the canvas check says it may stand in for it, pixel for pixel.
//!
//! `cargo run --release -p pz-client --example canvas_probe -- [--scene NAME] [--steps N] [--step-pixels P] [--zoom Z] [--size WxH] [--margin P] [--profile P] [--canvas-memory auto|full|reduced]`
//! Prints one line per step and a summary; exits 1 when a canvas that passed the check differs from the exact picture.
//!
//! With `--pairs N` it checks instead that a picture does not depend on the window it is drawn in: for N random cameras, facings, window
//! sizes and rectangles of the world that hold the window (a canvas of any size, with the window anywhere inside it), the window's part of
//! the canvas drawn with the window's depth references must equal the exact picture of the window, pixel for pixel
//! (`--seed N`, `--profile P`).
//!
//! With `--zoom-exact 1` it reports instead how far a held canvas, shown for the zoom of a pass, is from the exact picture of that pass's own
//! camera and zoom, over a zoom step of 29 passes (the game's zoom keys): from zoom 1.0 to 0.75 and to 1.25, and from 1.25 to 2.0 (the wheel's
//! range), each from a canvas drawn for the first zoom of the range. It prints the differing pixels per pass, their mean and their largest, and
//! exits 0: no bound has been measured yet.

#![recursion_limit = "256"]

use pz_render_shared::ecs::SharedWorld;
use pz_render_shared::gpu::CanvasMemory;
use pz_render_shared::world::{ErosionSetup, WorldLoad, WorldMap, WorldSeed, open_world};
use pz_render_vanilla::{create_frame_maker, create_painter, create_view};
use std::sync::{Arc, RwLock};
#[path = "common/random_views.rs"]
#[allow(dead_code, reason = "shared with partition_probe, which uses the crops")]
mod random_views;
use pz_core::local_config::{oracle_install, repo_root};
use pz_render_shared::ecs::resources::gpu::Show;
use pz_render_shared::frame::canvas_area as client_canvas_area;
use pz_render_shared::frame::{CanvasBudget, PictureMap, WorldRect};
use pz_render_shared::gpu::{AdapterPreference, GpuContext};
use pz_render_shared::lighting::vision_shadow::{VisionShadow, polygon_for_view};
use pz_render_shared::output::Picture;
use pz_render_shared::projection::FollowedPosition;
use pz_render_shared::rules::RenderRules;
use pz_render_shared::types::canvas_depth::CanvasDepth;
use pz_render_shared::types::canvas_textures::CanvasTextures;
use pz_render_shared::view::{
	FrameMaker, RenderTarget, RenderView, ViewDescription, ViewStart, WorldPainter,
	make_canvas_textures,
};
use random_views::{CameraWalk, window_around};

/// The scene the client opens on when none is named.
const DEFAULT_SCENE: &str = "r_cam";

struct Settings {
	scene: String,
	steps: usize,
	step_pixels: f64,
	zoom: f64,
	size: (u32, u32),
	/// Pixels of margin around the window; the client's own margin (half a window) when not given.
	margin: Option<i64>,
	/// The render profile: `faithful` or `faithful-cosmetic` (the player's default).
	profile: String,
	/// Random window and canvas pairs to compare instead of walking a path (0: walk).
	pairs: usize,
	/// Compare a held canvas shown at the zooms of a step with the exact pictures of those zooms (0: off).
	zoom_exact: usize,
	seed: u64,
	/// The atlas and canvas sizes: `full` or `reduced` (the pictures must be the same).
	memory: CanvasMemory,
}

fn main() {
	std::process::exit(match run(parse(std::env::args().skip(1).collect())) {
		Ok(0) => 0,
		Ok(differing) => {
			eprintln!("{differing} steps differ from the exact picture");
			1
		}
		Err(message) => {
			eprintln!("canvas_probe: {message}");
			2
		}
	});
}

fn parse(args: Vec<String>) -> Settings {
	let mut settings = Settings {
		scene: DEFAULT_SCENE.to_owned(),
		steps: 40,
		step_pixels: 24.0,
		zoom: 1.0,
		size: (1280, 720),
		margin: None,
		profile: "faithful".to_owned(),
		pairs: 0,
		zoom_exact: 0,
		seed: 1,
		memory: CanvasMemory::Auto,
	};
	let mut rest = args.iter();
	while let Some(flag) = rest.next() {
		let value = rest.next().expect("every flag takes a value");
		match flag.as_str() {
			"--scene" => settings.scene = value.clone(),
			"--steps" => settings.steps = value.parse().expect("a number"),
			"--step-pixels" => settings.step_pixels = value.parse().expect("a number"),
			"--profile" => settings.profile = value.clone(),
			"--margin" => settings.margin = Some(value.parse().expect("a number")),
			"--canvas-memory" => {
				settings.memory = CanvasMemory::parse(value).expect("auto, full or reduced")
			}
			"--pairs" => settings.pairs = value.parse().expect("a number"),
			"--zoom-exact" => settings.zoom_exact = value.parse().expect("a number"),
			"--seed" => settings.seed = value.parse().expect("a number"),
			"--zoom" => settings.zoom = value.parse().expect("a number"),
			"--size" => {
				let (w, h) = value.split_once('x').expect("WxH");
				settings.size = (w.parse().expect("width"), h.parse().expect("height"));
			}
			other => panic!("unknown option {other}"),
		}
	}
	settings
}

/// What both modes of the probe draw with: the exact view, the painter and frame maker of canvases, the world and the rules.
struct Rig<'a> {
	start: ViewStart,
	exact_view: Box<dyn RenderView + 'a>,
	painter: Arc<dyn WorldPainter>,
	canvas_frames: FrameMaker,
	world: SharedWorld,
	map: Arc<RwLock<WorldMap>>,
	rules: RenderRules,
	budget: CanvasBudget,
	/// Views whose polygon cast the way a window casts it was not the polygon of the exact frame.
	polygons_unequal: usize,
}

impl<'a> Rig<'a> {
	fn open(
		settings: &Settings,
		context: &'a GpuContext,
	) -> Result<Rig<'a>, String> {
		let install = oracle_install().map_err(|e| e.to_string())?;
		let scene = repo_root().join(format!("tools/oracle/screen_scenes/{}.json", settings.scene));
		let start = ViewStart::from_scene_file(&scene, None)?;
		let mut exact_view = create_view(context, &install).map_err(|e| e.to_string())?;
		let rules =
			RenderRules::for_profile::<&str>(&settings.profile, &[]).map_err(|e| e.to_string())?;
		exact_view.frame_maker().set_rules(rules);
		let painter = create_painter(context);
		let mut canvas_frames = create_frame_maker(&install);
		canvas_frames.set_rules(rules);
		let budget = settings.memory.budget(context);
		canvas_frames.set_canvas_budget(budget);
		if settings.pairs == 0 && settings.zoom_exact == 0 {
			// The pair check draws canvases itself, with no agreement check, to test the painter and the frame alone.
			canvas_frames.give_gpu(context.clone(), None);
		}
		let map =
			open_world(&install, &ErosionSetup::default_in(&repo_root()), WorldSeed::default())
				.map_err(|e| e.to_string())?;
		let map = Arc::new(RwLock::new(map));
		Ok(Rig {
			start,
			exact_view,
			painter,
			canvas_frames,
			world: map.clone(),
			map,
			rules,
			budget,
			polygons_unequal: 0,
		})
	}

	/// The vision polygon cast for a view the way a window casts it for each pass: over the casters the canvas maker last read.
	fn polygon_of(
		&self,
		view: &ViewDescription,
	) -> Option<Arc<VisionShadow>> {
		let casters = self.canvas_frames.vision_casters()?;
		polygon_for_view(view, &casters)
	}

	/// The exact picture of a view, drawn afresh.
	fn exact_picture(
		&mut self,
		view: &ViewDescription,
	) -> Result<Picture, String> {
		let (frame, _stats) =
			self.exact_view.frame_maker().make(view, &self.world).map_err(|e| e.to_string())?;
		if self.polygon_of(view).as_deref() != frame.vision_shadow.as_deref() {
			self.polygons_unequal += 1;
		}
		let mut exact = Picture {
			width: 0,
			height: 0,
			rgba: Vec::new(),
		};
		self.exact_view
			.draw_frame(&frame, RenderTarget::Picture(&mut exact))
			.map_err(|e| e.to_string())?;
		Ok(exact)
	}
}

fn differing_pixels(
	a: &Picture,
	b: &Picture,
) -> usize {
	a.rgba.chunks(4).zip(b.rgba.chunks(4)).filter(|(x, y)| x != y).count()
}

fn run(settings: Settings) -> Result<usize, String> {
	let context = GpuContext::open(AdapterPreference::Automatic).map_err(|e| e.to_string())?;
	let mut rig = Rig::open(&settings, &context)?;
	if settings.pairs > 0 {
		return run_pairs(&settings, &context, &mut rig);
	}
	if settings.zoom_exact > 0 {
		return run_zoom_exact(&settings, &context, &mut rig);
	}
	let (mut shown, mut rebuilt, mut differing, mut rebuilt_by_redraw) = (0, 0, 0, 0);
	let (mut paint_times, mut repaint_times) = (Vec::new(), Vec::new());
	for step in 0..settings.steps {
		let along = step as f64 * settings.step_pixels / 64.0;
		let view = ViewDescription {
			player: 0,
			camera: FollowedPosition {
				x: rig.start.camera.x + along * 0.5,
				y: rig.start.camera.y + along * 0.3,
				level: rig.start.camera.level,
			},
			facing: rig.start.facing,
			zoom: settings.zoom,
			target_size: settings.size,
			lighting: rig.start.lighting,
			character_place: None,
			pose_serial: 0,
			flagged: None,
		};
		let window = view.picture_area();
		for area in view.areas_needed() {
			world_ensure(&rig.map, area);
		}
		let started = std::time::Instant::now();
		let (exact, reusable) =
			rig.canvas_frames.check_canvas(&view, &rig.world).map_err(|e| e.to_string())?;
		if let Some(held) = rig.canvas_frames.held_canvas()
			&& !reusable
		{
			if held.canvas.area.contains(&window) {
				if let Some(why) = held.map.first_difference(&exact.map, &window, &rig.rules) {
					println!("   not reusable: {why}");
					if std::env::var_os("PROBE_CONTEXT").is_some() {
						print_context(&held.map, &exact.map, &window);
					}
				}
			} else {
				println!("   not reusable: the window leaves the canvas");
			}
		}
		let mut redrawn = false;
		if !reusable
			&& let Some(held) = rig.canvas_frames.held_canvas()
			&& held.canvas.area.contains(&window)
			&& let Some(painted) = rig.canvas_frames.repaint_canvas(&view, &rig.world, &exact)
		{
			repaint_times.push(started.elapsed());
			println!(
				"   redrawn {} sprites of {}x{}",
				painted.stats.sprites_drawn, held.canvas.area.width, held.canvas.area.height
			);
			redrawn = true;
		}
		if !reusable && !redrawn {
			let area = canvas_area(&window, settings.margin, &rig.budget);
			for chunk in view.areas_needed_for(area) {
				world_ensure(&rig.map, chunk);
			}
			let started = std::time::Instant::now();
			let painted = [area, window]
				.into_iter()
				.find_map(|area| {
					rig.canvas_frames
						.paint_canvas(&view, area, &rig.world, &exact)
						.map_err(|e| e.to_string())
						.transpose()
				})
				.ok_or("no canvas could be drawn")??;
			paint_times.push(started.elapsed());
			println!(
				"   canvas of {}x{} drawn with {} sprites",
				painted.canvas.area.width, painted.canvas.area.height, painted.stats.sprites_drawn
			);
			rebuilt += 1;
		}
		let held = rig.canvas_frames.held_canvas().expect("a canvas was made");
		let (texture, area) = (&held.canvas.texture, &held.canvas.area);
		let polygon = rig.polygon_of(&view);
		let shown_picture = show(
			&context,
			&*rig.painter,
			(texture, held.canvas.depth.clone(), *area, polygon),
			&window,
			&view,
			&rig.rules,
		)?;
		let exact = rig.exact_picture(&view)?;
		let count = differing_pixels(&shown_picture, &exact);
		if count > 0
			&& let Ok(dir) = std::env::var("PROBE_DUMP")
		{
			std::fs::write(
				format!("{dir}/step{step}_canvas.png"),
				shown_picture.to_png().expect("png"),
			)
			.expect("write");
			std::fs::write(format!("{dir}/step{step}_exact.png"), exact.to_png().expect("png"))
				.expect("write");
		}
		rebuilt_by_redraw += usize::from(redrawn);
		shown += usize::from(reusable);
		differing += usize::from(count > 0);
		println!(
			"step {step:3} {} differing pixels: {count}",
			if reusable {
				"scrolled"
			} else if redrawn {
				"redrawn "
			} else {
				"rebuilt "
			}
		);
	}
	println!(
		"CPU time of the call: {} whole paints, mean {:.2} ms; {} repaints, mean {:.2} ms",
		paint_times.len(),
		mean_ms(&paint_times),
		repaint_times.len(),
		mean_ms(&repaint_times)
	);
	println!(
		"{} steps: {shown} scrolled, {rebuilt_by_redraw} redrawn in part, {rebuilt} canvases drawn whole, {differing} differ",
		settings.steps
	);
	Ok(differing)
}

/// The window sizes of the pair check, in pixels.
const PAIR_WINDOW_SIZES: [(u32, u32); 5] =
	[(640, 480), (1024, 768), (1280, 720), (1600, 900), (1920, 1080)];
/// Camera steps of one random path in the pair check.
const PAIR_PATH_STEPS: usize = 25;

/// For random cameras, facings and window sizes: the picture of the window out of a canvas of a random rectangle that holds it, drawn with
/// the window's depth references, against the window's exact picture.
fn run_pairs(
	settings: &Settings,
	context: &GpuContext,
	rig: &mut Rig,
) -> Result<usize, String> {
	let mut walk =
		CameraWalk::new(rig.start.camera, rig.start.facing, settings.seed, PAIR_PATH_STEPS);
	let (mut differing, mut differing_pixels_total) = (0, 0);
	for pair in 0..settings.pairs {
		let (camera, facing) = walk.next_step();
		let size = PAIR_WINDOW_SIZES[walk.dice.below(PAIR_WINDOW_SIZES.len() as i64) as usize];
		let view = ViewDescription {
			player: 0,
			camera,
			facing,
			zoom: 1.0,
			target_size: size,
			lighting: rig.start.lighting,
			character_place: None,
			pose_serial: 0,
			flagged: None,
		};
		let window = view.picture_area();
		let area = window_around(&window, &mut walk.dice);
		for chunk in view.areas_needed_for(area) {
			world_ensure(&rig.map, chunk);
		}
		let exact_map = rig.canvas_frames.map_of(&view, &rig.world);
		let mapped = rig
			.canvas_frames
			.make_canvas(&view, area, &rig.world, Some(exact_map.references))
			.map_err(|e| e.to_string())?;
		let (texture, depth) =
			make_canvas_textures(&context.device, (area.width as u32, area.height as u32));
		rig.painter
			.paint(
				&mapped.frame,
				CanvasTextures {
					colour: &texture,
					depth: &depth,
				},
			)
			.map_err(|e| e.to_string())?;
		let depth = Arc::new(CanvasDepth {
			texture: depth,
			smallest_key: exact_map.references.smallest_key,
		});
		let polygon = rig.polygon_of(&view);
		let shown = show(
			context,
			&*rig.painter,
			(&texture, depth, area, polygon),
			&window,
			&view,
			&rig.rules,
		)?;
		let exact = rig.exact_picture(&view)?;
		let count = differing_pixels(&shown, &exact);
		if count > 0
			&& let Ok(dir) = std::env::var("PROBE_DUMP")
		{
			std::fs::write(format!("{dir}/pair{pair}_canvas.png"), shown.to_png().expect("png"))
				.expect("write");
			std::fs::write(format!("{dir}/pair{pair}_exact.png"), exact.to_png().expect("png"))
				.expect("write");
		}
		differing += usize::from(count > 0);
		differing_pixels_total += count;
		if count > 0 || pair % 100 == 0 {
			println!(
				"pair {pair:5}: window {}x{} in a canvas of {}x{} at ({}, {}), {count} differing pixels",
				window.width,
				window.height,
				area.width,
				area.height,
				window.left - area.left,
				window.top - area.top
			);
		}
	}
	println!(
		"{} pairs, {differing} differ ({differing_pixels_total} pixels), {} polygons unlike the exact frame's, profile {}",
		settings.pairs, rig.polygons_unequal, settings.profile
	);
	Ok(differing + rig.polygons_unequal)
}

/// The zoom ranges of the zoom-exact report, from the zoom the canvas is drawn for to the zoom the step ends at.
const ZOOM_RANGES: [(f64, f64); 3] = [(1.0, 0.75), (1.0, 1.25), (1.25, 2.0)];
/// Passes of one zoom step (the game's zoom keys: 29 drawn frames at 165 Hz).
const ZOOM_STEP_PASSES: usize = 29;

/// For each zoom range: a canvas drawn for the first zoom, the window's part of it for each zoom of the step, against the exact picture of
/// that zoom. Prints the differing pixels of every pass and their mean and largest per range.
fn run_zoom_exact(
	settings: &Settings,
	context: &GpuContext,
	rig: &mut Rig,
) -> Result<usize, String> {
	let (camera, facing, lighting) = (rig.start.camera, rig.start.facing, rig.start.lighting);
	for (from, to) in ZOOM_RANGES {
		let view_at = |zoom: f64| ViewDescription {
			player: 0,
			camera,
			facing,
			zoom,
			target_size: settings.size,
			lighting,
			character_place: None,
			pose_serial: 0,
			flagged: None,
		};
		let first = view_at(from);
		let area = canvas_area(&first.picture_area(), settings.margin, &rig.budget);
		for chunk in first.areas_needed_for(area) {
			world_ensure(&rig.map, chunk);
		}
		let exact_map = rig.canvas_frames.map_of(&first, &rig.world);
		let mapped = rig
			.canvas_frames
			.make_canvas(&first, area, &rig.world, Some(exact_map.references))
			.map_err(|e| e.to_string())?;
		let (texture, depth) =
			make_canvas_textures(&context.device, (area.width as u32, area.height as u32));
		rig.painter
			.paint(
				&mapped.frame,
				CanvasTextures {
					colour: &texture,
					depth: &depth,
				},
			)
			.map_err(|e| e.to_string())?;
		let depth = Arc::new(CanvasDepth {
			texture: depth,
			smallest_key: exact_map.references.smallest_key,
		});
		let mut counts = Vec::new();
		for pass in 1..=ZOOM_STEP_PASSES {
			let zoom = from + (to - from) * pass as f64 / ZOOM_STEP_PASSES as f64;
			let view = view_at(zoom);
			let window = view.picture_area();
			if !area.contains(&window) {
				println!("zoom {zoom:.4}: the part leaves the canvas");
				continue;
			}
			for chunk in view.areas_needed() {
				world_ensure(&rig.map, chunk);
			}
			let shown = show(
				context,
				&*rig.painter,
				(&texture, depth.clone(), area, None),
				&window,
				&view,
				&rig.rules,
			)?;
			let exact = rig.exact_picture(&view)?;
			counts.push(differing_pixels(&shown, &exact));
		}
		let mean = counts.iter().sum::<usize>() as f64 / counts.len().max(1) as f64;
		let largest = counts.iter().max().copied().unwrap_or(0);
		println!("zoom {from} to {to}: differing pixels per pass {counts:?}");
		println!(
			"zoom {from} to {to}: {} passes, mean {mean:.1}, largest {largest} of {} pixels",
			counts.len(),
			u64::from(settings.size.0) * u64::from(settings.size.1)
		);
	}
	Ok(0)
}

/// The canvas rectangle for a window: the client's, or a fixed margin on every side.
fn canvas_area(
	window: &WorldRect,
	margin: Option<i64>,
	budget: &CanvasBudget,
) -> WorldRect {
	let Some(m) = margin else {
		return client_canvas_area(window, budget);
	};
	WorldRect {
		left: window.left - m,
		top: window.top - m,
		width: window.width + 2 * m,
		height: window.height + 2 * m,
	}
}

fn world_ensure(
	world: &Arc<RwLock<WorldMap>>,
	area: pz_render_shared::world::SquareArea,
) {
	world.write().expect("the only holder").ensure_area(area);
}

/// The window's picture from the canvas, read back.
fn show(
	context: &GpuContext,
	painter: &dyn pz_render_shared::view::WorldPainter,
	(canvas, depth, area, polygon): (
		&wgpu::Texture,
		Arc<CanvasDepth>,
		WorldRect,
		Option<Arc<VisionShadow>>,
	),
	window: &WorldRect,
	view: &ViewDescription,
	rules: &RenderRules,
) -> Result<Picture, String> {
	let size = view.target_size;
	let target = context.device.create_texture(&wgpu::TextureDescriptor {
		label: Some("probe picture"),
		size: wgpu::Extent3d {
			width: size.0,
			height: size.1,
			depth_or_array_layers: 1,
		},
		mip_level_count: 1,
		sample_count: 1,
		dimension: wgpu::TextureDimension::D2,
		format: wgpu::TextureFormat::Rgba8Unorm,
		usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
		view_formats: &[],
	});
	painter.show(&Show {
		canvas: canvas.clone(),
		depth,
		origin: ((window.left - area.left) as u32, (window.top - area.top) as u32),
		picture: (window.width as u32, window.height as u32),
		window: size,
		phase: (0, 0),
		rules: *rules,
		target: target.clone(),
		polygon,
		marker: Vec::new(),
		bodies: Vec::new(),
		weather: None,
		season_tint: 0.0,
		outlines: Default::default(),
		zoom: 1.0,
	});
	read_texture(context, &target, size)
}

fn read_texture(
	context: &GpuContext,
	texture: &wgpu::Texture,
	size: (u32, u32),
) -> Result<Picture, String> {
	let row = (size.0 * 4).div_ceil(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT)
		* wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
	let buffer = context.device.create_buffer(&wgpu::BufferDescriptor {
		label: Some("probe readback"),
		size: u64::from(row) * u64::from(size.1),
		usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
		mapped_at_creation: false,
	});
	let mut encoder = context.device.create_command_encoder(&Default::default());
	encoder.copy_texture_to_buffer(
		texture.as_image_copy(),
		wgpu::TexelCopyBufferInfo {
			buffer: &buffer,
			layout: wgpu::TexelCopyBufferLayout {
				offset: 0,
				bytes_per_row: Some(row),
				rows_per_image: Some(size.1),
			},
		},
		wgpu::Extent3d {
			width: size.0,
			height: size.1,
			depth_or_array_layers: 1,
		},
	);
	context.queue.submit([encoder.finish()]);
	let slice = buffer.slice(..);
	let (sender, receiver) = std::sync::mpsc::channel();
	slice.map_async(wgpu::MapMode::Read, move |r| {
		let _ = sender.send(r);
	});
	context.wait_until_idle();
	receiver.recv().map_err(|e| e.to_string())?.map_err(|e| e.to_string())?;
	let mapped = slice.get_mapped_range().map_err(|e| e.to_string())?;
	let mut rgba = Vec::new();
	for line in mapped.chunks_exact(row as usize).take(size.1 as usize) {
		rgba.extend_from_slice(&line[..(size.0 * 4) as usize]);
	}
	Ok(Picture {
		width: size.0,
		height: size.1,
		rgba,
	})
}

/// The sprites round the first place the two lists differ in the window, for finding why: name, tile, pass and alpha of each.
fn print_context(
	canvas: &PictureMap,
	exact: &PictureMap,
	window: &WorldRect,
) {
	let in_window = |map: &PictureMap| -> Vec<String> {
		map.placements
			.iter()
			.filter(|p| {
				p.left + map.area.left < window.right()
					&& p.left + map.area.left + p.width > window.left
					&& p.top + map.area.top < window.bottom()
					&& p.top + map.area.top + p.height > window.top
			})
			.map(|p| format!("{} {:?} {:?} {}", p.image.name, p.tile, p.pass, p.alpha))
			.collect()
	};
	let (a, b) = (in_window(canvas), in_window(exact));
	let first = a.iter().zip(&b).position(|(x, y)| x != y).unwrap_or(0);
	println!("   lists of {} and {} sprites; first difference at {first}", a.len(), b.len());
	for index in first.saturating_sub(2)..(first + 6).min(a.len().min(b.len())) {
		println!("     {index}: canvas {} | exact {}", a[index], b[index]);
	}
}

fn mean_ms(times: &[std::time::Duration]) -> f64 {
	times.iter().map(|t| t.as_secs_f64() * 1000.0).sum::<f64>() / times.len().max(1) as f64
}
