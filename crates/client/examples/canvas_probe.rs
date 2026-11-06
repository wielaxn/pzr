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

use pz_client::options::DEFAULT_SCENE;
use pz_client::scene::CanvasMemory;
use pz_client::views::{RendererKind, choose_painter, choose_view};
use pz_client::world::ClientWorld;
#[path = "common/random_views.rs"]
#[allow(
	dead_code,
	reason = "shared with partition_probe, which uses the crops"
)]
mod random_views;
use pz_core::local_config::{oracle_install, repo_root};
use pz_render_shared::frame::{CanvasBudget, CanvasChange, PictureMap, WorldRect};
use pz_render_shared::gpu::{AdapterPreference, GpuContext};
use pz_render_shared::output::Picture;
use pz_render_shared::projection::FollowedPosition;
use pz_render_shared::rules::RenderRules;
use pz_render_shared::view::{
	FrameMaker, PixelRegion, RenderTarget, RenderView, ViewDescription, ViewStart, WorldPainter,
	canvas_description,
};
use random_views::{CameraWalk, window_around};
use std::sync::Arc;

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
	world: ClientWorld,
	rules: RenderRules,
	budget: CanvasBudget,
}

impl<'a> Rig<'a> {
	fn open(settings: &Settings, context: &'a GpuContext) -> Result<Rig<'a>, String> {
		let install = oracle_install().map_err(|e| e.to_string())?;
		let scene = repo_root().join(format!(
			"tools/oracle/screen_scenes/{}.json",
			settings.scene
		));
		let start = ViewStart::from_scene_file(&scene, None)?;
		let mut exact_view =
			choose_view(RendererKind::Vanilla, context, &install).map_err(|e| e.to_string())?;
		let rules =
			RenderRules::for_profile::<&str>(&settings.profile, &[]).map_err(|e| e.to_string())?;
		exact_view.frame_maker().rules = rules;
		let painter = choose_painter(RendererKind::Vanilla, context).map_err(|e| e.to_string())?;
		let mut canvas_frames = FrameMaker::open(&install);
		canvas_frames.rules = rules;
		let budget = settings.memory.budget(context);
		canvas_frames.set_canvas_budget(budget);
		Ok(Rig {
			start,
			exact_view,
			painter,
			canvas_frames,
			world: ClientWorld::open(&install)?,
			rules,
			budget,
		})
	}

	/// The exact picture of a view, drawn afresh.
	fn exact_picture(&mut self, view: &ViewDescription) -> Result<Picture, String> {
		let (frame, _stats) = self
			.exact_view
			.frame_maker()
			.make(view, self.world.view())
			.map_err(|e| e.to_string())?;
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

fn differing_pixels(a: &Picture, b: &Picture) -> usize {
	a.rgba
		.chunks(4)
		.zip(b.rgba.chunks(4))
		.filter(|(x, y)| x != y)
		.count()
}

fn run(settings: Settings) -> Result<usize, String> {
	let context = GpuContext::open(AdapterPreference::Automatic).map_err(|e| e.to_string())?;
	let mut rig = Rig::open(&settings, &context)?;
	if settings.pairs > 0 {
		return run_pairs(&settings, &context, &mut rig);
	}
	let mut canvas: Option<(wgpu::Texture, WorldRect, PictureMap)> = None;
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
		};
		let window = view.picture_area();
		for area in view.areas_needed() {
			world_ensure(&mut rig.world, area);
		}
		let exact_map = rig.canvas_frames.map_of(&view, rig.world.view());
		if let Some((_, area, map)) = canvas.as_ref() {
			if area.contains(&window) {
				if let Some(why) = map.first_difference(&exact_map, &window, &rig.rules) {
					println!("   not reusable: {why}");
					if std::env::var_os("PROBE_CONTEXT").is_some() {
						print_context(map, &exact_map, &window);
					}
				}
			} else {
				println!("   not reusable: the window leaves the canvas");
			}
		}
		let reusable = canvas.as_ref().is_some_and(|(_, area, map)| {
			area.contains(&window) && map.same_in_window(&exact_map, &window, &rig.rules)
		});
		let mut redrawn = false;
		if !reusable
			&& let Some((held, area, map)) = canvas.as_ref()
			&& area.contains(&window)
			&& let Ok(CanvasChange::Redraw(change)) =
				rig.canvas_frames
					.change_canvas(&view, *area, rig.world.view(), map)
		{
			let texture = context
				.device
				.create_texture(&canvas_description((area.width as u32, area.height as u32)));
			let region = pixel_region(&change.region, area);
			let started = std::time::Instant::now();
			rig.painter
				.repaint(&change.frame, held, &texture, region)
				.map_err(|e| e.to_string())?;
			repaint_times.push(started.elapsed());
			if change.map.same_in_window(&exact_map, &window, &rig.rules) {
				println!(
					"   redrawn {}x{} of {}x{} with {} sprites",
					region.width,
					region.height,
					area.width,
					area.height,
					change.frame.draws.len()
				);
				canvas = Some((texture, *area, change.map));
				redrawn = true;
			}
		}
		if !reusable && !redrawn {
			let area = canvas_area(&window, settings.margin, &rig.budget);
			for chunk in view.areas_needed_for(area) {
				world_ensure(&mut rig.world, chunk);
			}
			let mapped = rig
				.canvas_frames
				.make_canvas(&view, area, rig.world.view(), Some(exact_map.references))
				.map_err(|e| e.to_string())?;
			let texture = context
				.device
				.create_texture(&canvas_description((area.width as u32, area.height as u32)));
			let started = std::time::Instant::now();
			rig.painter
				.paint(&mapped.frame, &texture)
				.map_err(|e| e.to_string())?;
			paint_times.push(started.elapsed());
			let exact_after = rig.canvas_frames.map_of(&view, rig.world.view());
			let agrees = mapped.map.same_in_window(&exact_after, &window, &rig.rules);
			println!("   canvas agrees with the exact list at its centre: {agrees}");
			if !agrees && std::env::var_os("PROBE_CONTEXT").is_some() {
				let why = mapped
					.map
					.first_difference(&exact_after, &window, &rig.rules);
				println!("   it differs: {}", why.unwrap_or_default());
				print_context(&mapped.map, &exact_after, &window);
			}
			canvas = Some((texture, area, mapped.map));
			rebuilt += 1;
		}
		let (texture, area, _) = canvas.as_ref().expect("a canvas was made");
		let shown_picture = show(
			&context,
			&*rig.painter,
			texture,
			*area,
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
			std::fs::write(
				format!("{dir}/step{step}_exact.png"),
				exact.to_png().expect("png"),
			)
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
const PAIR_WINDOW_SIZES: [(u32, u32); 5] = [
	(640, 480),
	(1024, 768),
	(1280, 720),
	(1600, 900),
	(1920, 1080),
];
/// Camera steps of one random path in the pair check.
const PAIR_PATH_STEPS: usize = 25;

/// For random cameras, facings and window sizes: the picture of the window out of a canvas of a random rectangle that holds it, drawn with
/// the window's depth references, against the window's exact picture.
fn run_pairs(settings: &Settings, context: &GpuContext, rig: &mut Rig) -> Result<usize, String> {
	let mut walk = CameraWalk::new(
		rig.start.camera,
		rig.start.facing,
		settings.seed,
		PAIR_PATH_STEPS,
	);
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
		};
		let window = view.picture_area();
		let area = window_around(&window, &mut walk.dice);
		for chunk in view.areas_needed_for(area) {
			world_ensure(&mut rig.world, chunk);
		}
		let exact_map = rig.canvas_frames.map_of(&view, rig.world.view());
		let mapped = rig
			.canvas_frames
			.make_canvas(&view, area, rig.world.view(), Some(exact_map.references))
			.map_err(|e| e.to_string())?;
		let texture = context
			.device
			.create_texture(&canvas_description((area.width as u32, area.height as u32)));
		rig.painter
			.paint(&mapped.frame, &texture)
			.map_err(|e| e.to_string())?;
		let shown = show(
			context,
			&*rig.painter,
			&texture,
			area,
			&window,
			&view,
			&rig.rules,
		)?;
		let count = differing_pixels(&shown, &rig.exact_picture(&view)?);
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
		"{} pairs, {differing} differ ({differing_pixels_total} pixels), profile {}",
		settings.pairs, settings.profile
	);
	Ok(differing)
}

/// The canvas rectangle for a window: the client's, or a fixed margin on every side.
fn canvas_area(window: &WorldRect, margin: Option<i64>, budget: &CanvasBudget) -> WorldRect {
	let Some(m) = margin else {
		return pz_client::scene::canvas_area(window, budget);
	};
	WorldRect {
		left: window.left - m,
		top: window.top - m,
		width: window.width + 2 * m,
		height: window.height + 2 * m,
	}
}

fn world_ensure(world: &mut ClientWorld, area: pz_render_shared::world::SquareArea) {
	world.ensure_area(area);
}

/// The window's picture from the canvas, read back.
fn show(
	context: &GpuContext,
	painter: &dyn pz_render_shared::view::WorldPainter,
	canvas: &wgpu::Texture,
	area: WorldRect,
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
	painter.show(
		canvas,
		(
			(window.left - area.left) as u32,
			(window.top - area.top) as u32,
		),
		(window.width as u32, window.height as u32),
		size,
		rules,
		&target,
	);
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
	receiver
		.recv()
		.map_err(|e| e.to_string())?
		.map_err(|e| e.to_string())?;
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
fn print_context(canvas: &PictureMap, exact: &PictureMap, window: &WorldRect) {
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
	println!(
		"   lists of {} and {} sprites; first difference at {first}",
		a.len(),
		b.len()
	);
	for index in first.saturating_sub(2)..(first + 6).min(a.len().min(b.len())) {
		println!("     {index}: canvas {} | exact {}", a[index], b[index]);
	}
}

/// The part of a canvas a region of the world covers, in the canvas's pixels.
fn pixel_region(region: &WorldRect, area: &WorldRect) -> PixelRegion {
	let left = (region.left - area.left).max(0);
	let top = (region.top - area.top).max(0);
	let right = (region.right() - area.left).min(area.width);
	let bottom = (region.bottom() - area.top).min(area.height);
	PixelRegion {
		x: left as u32,
		y: top as u32,
		width: (right - left).max(1) as u32,
		height: (bottom - top).max(1) as u32,
	}
}

fn mean_ms(times: &[std::time::Duration]) -> f64 {
	times.iter().map(|t| t.as_secs_f64() * 1000.0).sum::<f64>() / times.len().max(1) as f64
}
