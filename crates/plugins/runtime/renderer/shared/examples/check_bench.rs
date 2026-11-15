//! Times the CPU side of a moving camera without a GPU: for each camera step of a held pan key, the check of the canvas against the exact
//! picture (`FrameMaker::map_of`, per step of its work) and, when the canvas no longer holds, the canvas itself (`make_canvas`).
//!
//! `cargo run --release -p pz-render-shared --example check_bench -- [--scene NAME] [--steps N] [--size WxH] [--step-pixels P] [--phases] [--canvas-memory full|reduced]`
//! Prints the median, 90th and 95th percentile of the check, the number of canvases, and with `--phases` the mean of every step.

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use std::sync::{Arc, RwLock};

use pz_core::local_config::{oracle_install, repo_root};
use pz_render_shared::ecs::SharedWorld;
use pz_render_shared::frame::{CanvasBudget, PictureMap, WorldRect, canvas_area};
use pz_render_shared::projection::{FollowedPosition, screen_units_to_world};
use pz_render_shared::rules::RenderRules;
use pz_render_shared::view::{FrameMaker, ViewDescription, ViewStart};
use pz_render_shared::world::{ErosionSetup, WorldLoad, WorldMap, WorldSeed, open_world};

struct Settings {
	scene: String,
	steps: usize,
	step_pixels: f64,
	size: (u32, u32),
	phases: bool,
	/// Walk the path once before the measured walk, so every chunk, list and sprite of it has been seen (a camera that revisits).
	warm: bool,
	/// The render profile: `faithful` (the stock picture) or `faithful-cosmetic` (the player's default).
	profile: String,
	/// The atlas and canvas sizes (`--canvas-memory full|reduced`; there is no GPU here to ask).
	budget: CanvasBudget,
}

fn parse(args: Vec<String>) -> Settings {
	let mut settings = Settings {
		scene: "r_ero_c".to_owned(),
		steps: 300,
		step_pixels: 10.0,
		size: (1920, 1080),
		phases: false,
		warm: false,
		profile: "faithful".to_owned(),
		budget: CanvasBudget::FULL,
	};
	let mut rest = args.iter();
	while let Some(flag) = rest.next() {
		if flag == "--phases" {
			settings.phases = true;
			continue;
		}
		if flag == "--warm" {
			settings.warm = true;
			continue;
		}
		let value = rest.next().expect("every flag takes a value");
		match flag.as_str() {
			"--scene" => settings.scene = value.clone(),
			"--profile" => settings.profile = value.clone(),
			"--canvas-memory" => {
				settings.budget = match value.as_str() {
					"full" => CanvasBudget::FULL,
					"reduced" => CanvasBudget::REDUCED,
					other => panic!("--canvas-memory is full or reduced, not {other}"),
				}
			}
			"--steps" => settings.steps = value.parse().expect("a number"),
			"--step-pixels" => settings.step_pixels = value.parse().expect("a number"),
			"--size" => {
				let (w, h) = value.split_once('x').expect("WxH");
				settings.size = (w.parse().expect("width"), h.parse().expect("height"));
			}
			other => panic!("unknown option {other}"),
		}
	}
	settings
}

fn percentile(
	sorted: &[Duration],
	fraction: f64,
) -> Duration {
	sorted[((sorted.len() - 1) as f64 * fraction).round() as usize]
}

fn main() {
	let settings = parse(std::env::args().skip(1).collect());
	let install = oracle_install().expect("the install in .local/config.toml");
	let scene = repo_root().join(format!("tools/oracle/screen_scenes/{}.json", settings.scene));
	let start = ViewStart::from_scene_file(&scene, None).expect("the scene");
	let rules = RenderRules::for_profile::<&str>(&settings.profile, &[]).expect("a render profile");
	let mut frames = FrameMaker::open(&install);
	frames.set_rules(rules);
	frames.set_canvas_budget(settings.budget);
	let map = open_world(&install, &ErosionSetup::default_in(&repo_root()), WorldSeed::default())
		.expect("the world");
	let map: Arc<RwLock<WorldMap>> = Arc::new(RwLock::new(map));
	let world: SharedWorld = map.clone();
	let (dx, dy) = screen_units_to_world(settings.step_pixels * 64.0 / 64.0, 0.0);
	let mut position = start.camera;
	let mut canvas: Option<(WorldRect, PictureMap)> = None;
	let (mut checks, mut canvases, mut answers) = (Vec::new(), Vec::new(), Vec::new());
	let mut whole_atlases = 0;
	let mut canvas_phases: BTreeMap<&'static str, (Duration, u32)> = BTreeMap::new();
	let mut phase_totals: BTreeMap<&'static str, (Duration, u32)> = BTreeMap::new();
	let passes = if settings.warm {
		2
	} else {
		1
	};
	for step in 0..settings.steps * passes {
		let (pass, step) = (step / settings.steps, step % settings.steps);
		let measured = pass + 1 == passes;
		if step == 0 {
			canvas = None;
			position = start.camera;
		}
		let sign = if step < settings.steps / 2 {
			1.0
		} else {
			-1.0
		};
		position = FollowedPosition {
			x: position.x + sign * dx,
			y: position.y + sign * dy,
			level: position.level,
		};
		let view = ViewDescription {
			player: 0,
			camera: position,
			facing: start.facing,
			zoom: 1.0,
			target_size: settings.size,
			lighting: start.lighting,
			character_place: None,
			pose_serial: 0,
			flagged: None,
		};
		let window = view.picture_area();
		for area in view.areas_needed_for(window) {
			map.write().expect("the only holder").ensure_area(area);
		}
		let started = Instant::now();
		let exact = frames.map_of(&view, &world);
		let reusable = canvas.as_ref().is_some_and(|(area, map)| {
			area.contains(&window) && map.same_in_window(&exact, &window, &rules)
		});
		let check = started.elapsed();
		if measured && step > 5 {
			checks.push(check);
			for lap in &exact.phases {
				let total = phase_totals.entry(lap.name).or_default();
				total.0 += lap.duration;
				total.1 += 1;
			}
		}
		if reusable {
			if measured && step > 5 {
				answers.push(check);
			}
			continue;
		}
		let area = canvas_area(&window, &settings.budget);
		for chunk in view.areas_needed_for(area) {
			map.write().expect("the only holder").ensure_area(chunk);
		}
		let started = Instant::now();
		let mapped =
			frames.make_canvas(&view, area, &world, Some(exact.references)).expect("a canvas");
		if measured && step > 5 {
			whole_atlases += usize::from(mapped.frame.atlas_delta.is_none());
			if mapped.frame.atlas_delta.is_none() && std::env::var_os("BENCH_ATLAS").is_some() {
				println!(
					"whole atlas {:?} for {} sprites",
					mapped.stats.atlas_size,
					mapped.frame.draws.len()
				);
			}
			for lap in &mapped.stats.phases {
				let total = canvas_phases.entry(lap.name).or_default();
				total.0 += lap.duration;
				total.1 += 1;
			}
			canvases.push(started.elapsed());
			answers.push(check + started.elapsed());
		}
		canvas = Some((area, mapped.map));
	}
	println!(
		"canvases drawn with a whole atlas of their own (the persistent atlas was too small): {whole_atlases}"
	);
	report(&settings, checks, canvases, answers, phase_totals, canvas_phases);
}

fn report(
	settings: &Settings,
	mut checks: Vec<Duration>,
	mut canvases: Vec<Duration>,
	mut answers: Vec<Duration>,
	phase_totals: BTreeMap<&'static str, (Duration, u32)>,
	canvas_phases: BTreeMap<&'static str, (Duration, u32)>,
) {
	checks.sort();
	canvases.sort();
	answers.sort();
	let ms = |d: Duration| d.as_secs_f64() * 1000.0;
	println!(
		"{}x{} {}: {} checks: median {:.2} ms, p90 {:.2} ms, p95 {:.2} ms; {} canvases (CPU part) median {:.1} ms",
		settings.size.0,
		settings.size.1,
		settings.profile,
		checks.len(),
		ms(percentile(&checks, 0.5)),
		ms(percentile(&checks, 0.9)),
		ms(percentile(&checks, 0.95)),
		canvases.len(),
		canvases.get(canvases.len() / 2).map_or(0.0, |d| ms(*d)),
	);
	println!(
		"  answers (check, plus the canvas when it failed): median {:.2} ms, p90 {:.2} ms, p95 {:.2} ms",
		ms(percentile(&answers, 0.5)),
		ms(percentile(&answers, 0.9)),
		ms(percentile(&answers, 0.95)),
	);
	if settings.phases {
		for (name, (total, count)) in phase_totals {
			println!("  {name:24} {:.3} ms", ms(total) / f64::from(count));
		}
		println!("  steps of a canvas, CPU part:");
		for (name, (total, count)) in canvas_phases {
			println!("  {name:24} {:.3} ms", ms(total) / f64::from(count));
		}
	}
}
