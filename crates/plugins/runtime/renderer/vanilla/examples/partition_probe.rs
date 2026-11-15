//! Checks the parts of a picture that are kept or worked out on demand against the same picture made from scratch.
//!
//! For random cameras and facings in built-up scenes it makes the cut-away plan and the placed sprites of the picture twice, once the way
//! the window does (squares and sight squares kept from picture to picture, sight answered when the rules ask) and once with nothing kept,
//! and requires them equal: every cut flag, every collapsed building, the could-see and can-see flags of every square of the plan's area,
//! and every placed sprite with its place, pass, alpha and light.
//!
//! It also checks that a picture does not depend on the window: for each camera it draws three rectangles of the world (the window's, and two
//! of random size and place that both hold a random crop of it) as the same player sees them and requires the sprites that reach the crop to
//! be the same in all three, in the same order with the same passes, fades and shifts, under the window's own depth references (the pixels
//! themselves are compared by `canvas_probe`).
//!
//! The cameras walk random paths (a few steps of a fraction of a square, the facing turning now and then), so the kept parts are
//! checked as they are reused, not only when they are made.
//!
//! `cargo run --release -p pz-render-vanilla --example partition_probe -- [--scene NAME]... [--paths N] [--steps N] [--seed N] [--size WxH] [--profile NAME]`
//! Prints a line per scene and exits 1 when anything differs.

use std::sync::{Arc, RwLock};

#[path = "common/random_views.rs"]
mod random_views;
use pz_core::local_config::{oracle_install, repo_root};
use pz_render_shared::ecs::SharedWorld;
use pz_render_shared::frame::CutawayPlan;
use pz_render_shared::rules::RenderRules;
use pz_render_shared::scene::Shot;
use pz_render_shared::view::{FrameMaker, ViewDescription, ViewStart};
use pz_render_shared::world::{
	ErosionSetup, SquareArea, WorldLoad, WorldMap, WorldSeed, open_world,
};
use random_views::{CameraWalk, Dice, crop_of, window_around};

/// The world of the probe: the map, which the probe loads into, and the handle the renderer reads it by.
struct ProbeWorld {
	map: Arc<RwLock<WorldMap>>,
	shared: SharedWorld,
}

impl ProbeWorld {
	fn open(install: &std::path::Path) -> ProbeWorld {
		let map =
			open_world(install, &ErosionSetup::default_in(&repo_root()), WorldSeed::default())
				.expect("the world");
		let map = Arc::new(RwLock::new(map));
		ProbeWorld {
			shared: map.clone(),
			map,
		}
	}

	fn ensure_area(
		&self,
		area: SquareArea,
	) {
		self.map.write().expect("the only holder").ensure_area(area);
	}
}

struct Settings {
	scenes: Vec<String>,
	paths: usize,
	steps: usize,
	seed: u64,
	size: (u32, u32),
	profile: String,
}

fn parse(args: Vec<String>) -> Settings {
	let mut settings = Settings {
		scenes: Vec::new(),
		paths: 20,
		steps: 50,
		seed: 1,
		size: (1280, 720),
		profile: "faithful".to_owned(),
	};
	let mut rest = args.iter();
	while let Some(flag) = rest.next() {
		let value = rest.next().expect("every flag takes a value");
		match flag.as_str() {
			"--scene" => settings.scenes.push(value.clone()),
			"--paths" => settings.paths = value.parse().expect("a number"),
			"--steps" => settings.steps = value.parse().expect("a number"),
			"--profile" => settings.profile = value.clone(),
			"--seed" => settings.seed = value.parse().expect("a number"),
			"--size" => {
				let (w, h) = value.split_once('x').expect("WxH");
				settings.size = (w.parse().expect("width"), h.parse().expect("height"));
			}
			other => panic!("unknown option {other}"),
		}
	}
	if settings.scenes.is_empty() {
		settings.scenes = vec!["r_ero_c".to_owned(), "r_house_out".to_owned()];
	}
	settings
}

fn main() {
	let settings = parse(std::env::args().skip(1).collect());
	let mut differing = 0;
	for scene in &settings.scenes {
		differing += check_scene(scene, &settings);
	}
	if differing > 0 {
		eprintln!("{differing} cameras differ");
		std::process::exit(1);
	}
}

fn check_scene(
	scene: &str,
	settings: &Settings,
) -> usize {
	let install = oracle_install().expect("the install in .local/config.toml");
	let path = repo_root().join(format!("tools/oracle/screen_scenes/{scene}.json"));
	let start = ViewStart::from_scene_file(&path, None).expect("the scene");
	let mut frames = FrameMaker::open(&install);
	let rules = RenderRules::for_profile::<&str>(&settings.profile, &[]).expect("a render profile");
	frames.set_rules(rules);
	let world = ProbeWorld::open(&install);
	let mut walk = CameraWalk::new(start.camera, start.facing, settings.seed, settings.steps);
	let (mut differing, mut sight_squares, mut flagged, mut windows) = (0, 0, 0, 0);
	let total = settings.paths * settings.steps;
	for number in 0..total {
		let (position, facing) = walk.next_step();
		let view = ViewDescription {
			player: 0,
			camera: position,
			facing,
			zoom: 1.0,
			target_size: settings.size,
			lighting: start.lighting,
			character_place: None,
			pose_serial: 0,
			flagged: None,
		};
		for area in view.areas_needed_for(view.picture_area()) {
			world.ensure_area(area);
		}
		let reason = plan_difference(&view, &mut frames, &world, &mut sight_squares, &mut flagged)
			.or_else(|| {
				let kept_map = frames.map_of(&view, &world.shared);
				let scratch = frames.map_of_from_scratch(&view, &world.shared);
				kept_map.first_difference_anywhere(&scratch)
			})
			.or_else(|| {
				window_difference(&view, &mut frames, &world, &mut walk.dice, &mut windows)
			});
		if let Some(reason) = reason {
			differing += 1;
			println!("{scene} camera {number} at {:?} {:?}: {reason}", view.camera, view.facing);
		}
	}
	println!(
		"{scene}: {} cameras, {differing} differ ({sight_squares} squares compared for sight, {flagged} cut squares, {windows} window pairs)",
		total
	);
	differing
}

/// What differs between the cut-away plan made with kept squares and on-demand sight and the plan made from scratch, if anything.
fn plan_difference(
	view: &ViewDescription,
	frames: &mut FrameMaker,
	world: &ProbeWorld,
	sight_squares: &mut usize,
	flagged: &mut usize,
) -> Option<String> {
	let level = Shot::for_view(view).settings.z;
	let reference = frames.plan_of_from_scratch(view, &world.shared);
	let plan = frames.plan_of(view, &world.shared);
	*flagged += reference.flags.len();
	if plan.flags != reference.flags {
		return Some("another set of cut flags".to_owned());
	}
	if plan.collapsed != reference.collapsed {
		return Some("another set of collapsed buildings".to_owned());
	}
	sight_difference(&plan, &reference, level, sight_squares)
}

/// The first square whose could-see or can-see flag differs, over every square of the reference plan's map.
fn sight_difference(
	plan: &CutawayPlan,
	reference: &CutawayPlan,
	level: i32,
	compared: &mut usize,
) -> Option<String> {
	for (x, y, z) in reference.squares.places_on(level) {
		*compared += 1;
		let ours = (plan.squares.could_see(x, y, z), plan.squares.can_see(x, y, z));
		let theirs = (reference.squares.could_see(x, y, z), reference.squares.can_see(x, y, z));
		if ours != theirs {
			return Some(format!("sight of ({x}, {y}, {z}): {ours:?} against {theirs:?}"));
		}
	}
	None
}

/// What differs in a random crop of the window between the picture of the window and the pictures of two random rectangles that hold the
/// crop, for the player of `view`: the sprites that reach the crop must be the same, in the same order, with the same passes and fades.
fn window_difference(
	view: &ViewDescription,
	frames: &mut FrameMaker,
	world: &ProbeWorld,
	dice: &mut Dice,
	pairs: &mut usize,
) -> Option<String> {
	let crop = crop_of(&view.picture_area(), dice);
	let rects = [view.picture_area(), window_around(&crop, dice), window_around(&crop, dice)];
	let rules = frames.rules();
	let mut maps: Vec<_> = rects
		.iter()
		.map(|&rect| {
			for chunk in view.areas_needed_for(rect) {
				world.ensure_area(chunk);
			}
			frames.map_of_area(view, rect, &world.shared)
		})
		.collect();
	// The depth references (the smallest tile key and the northmost row of the pictures' sprites) belong to the picture and decide the ties of
	// roof-edge sheets; a canvas is drawn with the window's own, so the pictures are compared as they would be drawn with the window's.
	let references = maps[0].references;
	for map in &mut maps {
		map.references = references;
	}
	for (first, second) in [(0, 1), (0, 2), (1, 2)] {
		*pairs += 1;
		if let Some(why) = maps[first].first_difference(&maps[second], &crop, &rules) {
			return Some(format!(
				"crop {crop:?} of {:?} against {:?}: {why}",
				rects[first], rects[second]
			));
		}
	}
	None
}
