//! Offscreen render mode of the vanilla view: reads scene files (docs/dev/tool-formats.md, section 1) and writes
//! `<shot>.png`, `<shot>.json` (the sidecar) and `meta.json` into an output folder. No window is opened.
//!
//! ```text
//! vanilla_offscreen --scene NAME_OR_PATH [--scene ...] [--scene-list FILE] [--out DIR] [--size 1280x720] [--install DIR]
//!                   [--software] [--run-id ID] [--only TEXT] [--draw-table FILE] [--start-date [YEAR-]MONTH-DAY]
//!                   [--erosion-clock N] [--profile faithful|faithful-cosmetic|clean] [--setting SLUG=true|false] [--door-states [SCENES=]FILE]
//!                   [--door-states-dir DIR]
//!                   [--stock-sight DIR] [--stock-can-see DIR] [--stock-seen DIR] [--classes] [--through-window-pass] [--body-over-canvas]
//! ```
//!
//! `NAME` is a file of `tools/oracle/screen_scenes/`; anything with a `/` or a `.json` ending is a path;
//! `--scene-list` reads one such name per line. `--only`
//! keeps the shots whose name contains the text. `--through-window-pass` makes the picture of a character shot with the window's pass
//! from the held canvas (through the final pass); `--body-over-canvas` also leaves the body out of the canvas and lays it over the part in that pass. Exit status 0 only when every shot wrote its files and every
//! check of its sidecar passed.

mod character_shot;
mod class_map;
mod manifest;
mod options;
mod pixel_probe;
mod seam_checks;
mod shot_run;
mod stock_climate;
mod stock_items;
mod stock_curtains;
mod stock_lights;
mod stock_sight;
mod zombie_bodies;

use std::process::ExitCode;
use std::sync::{Arc, RwLock};
use std::time::Instant;

use pz_render_shared::scene::SceneFile;
use pz_render_shared::world::{WorldView, open_recipe};
use pz_render_vanilla::{GpuContext, TileRenderer, create_view};

use character_shot::CharacterRig;
use manifest::Manifest;
use options::Options;
use shot_run::ShotOutcome;

fn main() -> ExitCode {
	let args: Vec<String> = std::env::args().skip(1).collect();
	match Options::parse(&args).and_then(run) {
		Ok(true) => ExitCode::SUCCESS,
		Ok(false) => ExitCode::FAILURE,
		Err(message) => {
			eprintln!("vanilla_offscreen: {message}");
			ExitCode::from(2)
		}
	}
}

/// Renders every shot; true when all of them passed.
fn run(options: Options) -> Result<bool, String> {
	let started = Instant::now();
	let scenes = load_scenes(&options)?;
	std::fs::create_dir_all(&options.out)
		.map_err(|e| format!("cannot create {}: {e}", options.out.display()))?;
	let context = GpuContext::open(options.adapter).map_err(|e| e.to_string())?;
	eprintln!(
		"adapter: {} ({}){}",
		context.adapter_name,
		context.backend,
		if context.software {
			", software"
		} else {
			""
		}
	);
	let load_started = Instant::now();
	let world = Arc::new(RwLock::new(open_recipe(options.recipe()).map_err(|e| e.to_string())?));
	for warning in world
		.read()
		.expect("nothing else holds the world")
		.problems()
		.iter()
		.filter(|p| p.starts_with("erosion is off"))
	{
		eprintln!("WARNING: {warning}");
	}
	let mut view = create_view(&context, &options.install).map_err(|e| e.to_string())?;
	view.frame_maker().set_rules(options.rules);
	eprintln!("world and packs loaded in {:.1} s", load_started.elapsed().as_secs_f64());
	let renderer = TileRenderer::new(&context);
	let mut outcomes: Vec<ShotOutcome> = Vec::new();
	let mut character_rig: Option<CharacterRig> = None;
	for scene in &scenes {
		for shot in scene.shots().iter().filter(|s| options.wants(&s.shot_name)) {
			let outcome = if shot.character_drawing().is_some() {
				let rig =
					character_rig.get_or_insert_with(|| CharacterRig::new(&context, &options));
				shot_run::render_character_shot(shot, &options, &world, rig)
			} else {
				shot_run::render_shot(shot, &options, &world, view.as_mut(), &renderer)
			};
			eprintln!("{}", outcome.summary());
			outcomes.push(outcome);
		}
	}
	let manifest = Manifest::new(
		&options,
		&context,
		&world.read().expect("nothing else holds the world"),
		&view.frame_maker().problems(),
		&outcomes,
		started.elapsed(),
	);
	manifest.write(&options.out)?;
	let passed = outcomes.iter().filter(|o| o.passed()).count();
	eprintln!("{passed} of {} shots passed; output in {}", outcomes.len(), options.out.display());
	Ok(passed == outcomes.len() && !outcomes.is_empty())
}

fn load_scenes(options: &Options) -> Result<Vec<SceneFile>, String> {
	if options.scenes.is_empty() {
		return Err("give at least one --scene".to_owned());
	}
	options
		.scenes
		.iter()
		.map(|path| SceneFile::from_path(path).map_err(|e| e.to_string()))
		.collect()
}
