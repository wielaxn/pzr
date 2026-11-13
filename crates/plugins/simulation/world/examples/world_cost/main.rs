//! What one world costs: the heap a built world holds with no chunk made, the heap of the chunk window a game keeps round the player, and how long the
//! build takes. A game holds this once (`docs/design/world.md`, "One world per game"); a second copy would add all of it.
//!
//! ```text
//! world_cost [--out FILE] [--install DIR] [--builds N]
//! ```

use std::process::ExitCode;
use std::time::Instant;

use pz_core::WorldSeed;
use pz_probe_kit::counting_alloc::{self, CountingAllocator};
use pz_probe_kit::{config, files, options};
use pz_world::{ErosionSetup, SquareArea, WorldBuilder, WorldLoad, WorldRecipe};
use serde_json::json;

#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;

const DEFAULT_OUTPUT: &str = ".local/engine/world_cost/cost.json";
const BUILDS_FLAG: &str = "--builds";
const DEFAULT_BUILDS: usize = 3;
const BYTES_PER_MEGABYTE: f64 = 1_048_576.0;
/// The start square of the default new game, the middle of the window measured.
const START: (i32, i32) = (10_637, 10_267);
/// The chunks of the window the game keeps at 1280 by 720 and at 1920 by 1080 (a square window of that many chunks on a side).
const WINDOW_WIDTHS: [i32; 2] = [13, 19];
const CHUNK_SQUARES: i32 = 8;

fn main() -> ExitCode {
	let args: Vec<String> = std::env::args().skip(1).collect();
	match run(&args) {
		Ok(()) => ExitCode::SUCCESS,
		Err(message) => {
			eprintln!("world_cost: {message}");
			ExitCode::from(2)
		}
	}
}

fn run(args: &[String]) -> Result<(), String> {
	let options = options::parse(args, DEFAULT_OUTPUT, &[BUILDS_FLAG])?;
	let builds: usize = options.extra.get(BUILDS_FLAG).map_or(Ok(DEFAULT_BUILDS), |text| {
		text.parse().map_err(|_| format!("{BUILDS_FLAG}: a number"))
	})?;
	let recipe = || {
		let mut recipe =
			WorldRecipe::new(&options.install, ErosionSetup::default_in(&config::repo_root()));
		recipe.seed = WorldSeed::default();
		recipe
	};
	let mut seconds = Vec::new();
	for _ in 0..builds {
		let started = Instant::now();
		WorldBuilder::build(recipe()).map_err(|why| why.message)?;
		seconds.push(started.elapsed().as_secs_f64());
	}
	seconds.sort_by(f64::total_cmp);
	let before = counting_alloc::counts();
	counting_alloc::set_counting(true);
	let mut world = WorldBuilder::build(recipe()).map_err(|why| why.message)?;
	counting_alloc::set_counting(false);
	let built = counting_alloc::counts().since(before).live_bytes;
	let mut windows = Vec::new();
	for width in WINDOW_WIDTHS {
		let (before_window, margin) = (counting_alloc::counts(), width * CHUNK_SQUARES / 2);
		counting_alloc::set_counting(true);
		world.ensure_area(SquareArea::around(START.0, START.1, margin));
		counting_alloc::set_counting(false);
		let held = counting_alloc::counts().since(before_window).live_bytes;
		windows.push(json!({"chunks_a_side": width, "added_mb": held as f64 / BYTES_PER_MEGABYTE}));
	}
	let summary = json!({
		"build_seconds_median": seconds[seconds.len() / 2],
		"build_seconds_all": seconds,
		"built_world_heap_mb": built as f64 / BYTES_PER_MEGABYTE,
		"chunk_windows": windows,
	});
	files::write_json_pretty(&options.output, &summary)?;
	println!("{}", serde_json::to_string_pretty(&summary).map_err(|e| e.to_string())?);
	Ok(())
}
