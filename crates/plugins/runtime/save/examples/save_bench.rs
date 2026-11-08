//! Save time on a hand-built world: the save plugin's chain of systems against the same steps written as plain loops (read the file,
//! put the world in, write it, tell the world), and the cost of a tick when no save is asked for.
//!
//! `cargo run --release -p pz-persistence --example save_bench`. `SAVE_BENCH_SIDE` sets the block of chunks (default 16, so 256 files).

#[path = "../tests/support/mod.rs"]
mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use pz_entities::{App, Runner};
use pz_persistence::logic::rewrite_chunk_bytes;
use pz_persistence::{SavePlugin, SaveTrigger};
use pz_stages::SimStage;
use pz_world::build::SaveOverlay;
use pz_world::ecs::resources::state_requests::{StateRequest, StateRequests};
use pz_world::{StateChange, Terrain, WorldPlugin};

const DEFAULT_SIDE: i32 = 16;
const ROUNDS: usize = 9;
const IDLE_TICKS: u32 = 20_000;
const IDLE_ROUNDS: usize = 7;

fn scratch_folder() -> PathBuf {
	let folder = std::env::temp_dir().join(format!("pzr_save_bench_{}", std::process::id()));
	let _ = fs::remove_dir_all(&folder);
	fs::create_dir_all(&folder).expect("scratch folder");
	folder
}

fn write_files(
	folder: &Path,
	side: i32,
) -> SaveOverlay {
	let mut problems = Vec::new();
	let overlay = SaveOverlay::open(folder, Path::new(""), &mut problems).expect("opens");
	let bytes = support::matching_file().encode().expect("encodes");
	for x in 0..side {
		for y in 0..side {
			let path = overlay.chunk_path((x, y));
			fs::create_dir_all(path.parent().expect("parent")).expect("folder");
			fs::write(path, &bytes).expect("file");
		}
	}
	overlay
}

fn runner(
	side: i32,
	folder: &Path,
	with_save: bool,
) -> Runner {
	let mut problems = Vec::new();
	let overlay = SaveOverlay::open(folder, Path::new(""), &mut problems).expect("opens");
	let mut app = App::new(&SimStage::ALL);
	app.add_plugin(WorldPlugin::with_terrain(Terrain::new(support::flat_world(side))));
	if with_save {
		app.add_plugin(SavePlugin::over(overlay));
	}
	app.finish().expect("plans")
}

/// Opens every door in the first round and shuts them in the next, so every chunk is dirty and every file changes.
fn flip_every_door(
	runner: &mut Runner,
	side: i32,
	open: bool,
) {
	let change = if open {
		StateChange::Open {
			keys: vec![],
		}
	} else {
		StateChange::Close
	};
	{
		let mut requests = runner.resources.write::<StateRequests>().expect("requests");
		for x in 0..side {
			for y in 0..side {
				requests.0.push(StateRequest {
					pos: support::door_square((x, y)),
					index: support::DOOR_INDEX,
					change: change.clone(),
				});
			}
		}
	}
	runner.tick();
}

fn median(mut times: Vec<Duration>) -> Duration {
	times.sort();
	times[times.len() / 2]
}

fn micros(time: Duration) -> f64 {
	time.as_secs_f64() * 1e6
}

fn plugin_save_time(
	side: i32,
	folder: &Path,
) -> Duration {
	let mut runner = runner(side, folder, true);
	let mut times = Vec::new();
	for round in 0..ROUNDS {
		flip_every_door(&mut runner, side, round % 2 == 0);
		runner.resources.write::<SaveTrigger>().expect("trigger").request();
		let start = Instant::now();
		runner.tick();
		times.push(start.elapsed());
	}
	median(times)
}

/// The same steps with no scheduler: for every dirty chunk read the file, put the world in, write it, and mark the chunk saved.
fn loop_save_time(
	side: i32,
	folder: &Path,
) -> Duration {
	let mut problems = Vec::new();
	let overlay = SaveOverlay::open(folder, Path::new(""), &mut problems).expect("opens");
	let mut runner = runner(side, folder, false);
	let mut times = Vec::new();
	for round in 0..ROUNDS {
		flip_every_door(&mut runner, side, round % 2 == 0);
		let start = Instant::now();
		let mut terrain = runner.resources.write::<Terrain>().expect("terrain");
		let dirty: Vec<_> = terrain
			.view()
			.loaded_chunks()
			.filter(|chunk| chunk.is_dirty())
			.map(|chunk| chunk.pos())
			.collect();
		let mut saved = Vec::new();
		for pos in dirty {
			let path = overlay.chunk_path(pos);
			let old = fs::read(&path).expect("file");
			let view = terrain.view();
			let chunk = view.chunk(pos).expect("loaded");
			let new =
				rewrite_chunk_bytes(&old, |bytes| overlay.decode_chunk(bytes), chunk, view.tiles())
					.expect("rewrites");
			if new != old {
				let part = path.with_extension("bin.part");
				fs::write(&part, &new).expect("part");
				fs::rename(&part, &path).expect("rename");
			}
			saved.push(pos);
		}
		for pos in saved {
			terrain.mark_chunk_saved(pos);
		}
		times.push(start.elapsed());
	}
	median(times)
}

fn load_time(
	side: i32,
	overlay: &SaveOverlay,
) -> Duration {
	let mut times = Vec::new();
	for _ in 0..ROUNDS {
		let start = Instant::now();
		for x in 0..side {
			for y in 0..side {
				overlay.read_chunk((x, y)).expect("a file").expect("decodes");
			}
		}
		times.push(start.elapsed());
	}
	median(times)
}

fn idle_tick_time(
	folder: &Path,
	with_save: bool,
) -> f64 {
	let mut runner = runner(1, folder, with_save);
	let mut per_tick = Vec::new();
	for _ in 0..IDLE_ROUNDS {
		let start = Instant::now();
		for _ in 0..IDLE_TICKS {
			runner.tick();
		}
		per_tick.push(start.elapsed() / IDLE_TICKS);
	}
	micros(median(per_tick))
}

fn main() {
	let side: i32 = std::env::var("SAVE_BENCH_SIDE")
		.ok()
		.and_then(|text| text.parse().ok())
		.unwrap_or(DEFAULT_SIDE);
	let folder = scratch_folder();
	let overlay = write_files(&folder, side);
	let chunks = side * side;
	println!("chunks {chunks}, rounds {ROUNDS} (median), every chunk dirty with one changed door");
	let load = load_time(side, &overlay);
	println!(
		"load: read and decode {chunks} files {:.0} us ({:.1} us a file)",
		micros(load),
		micros(load) / f64::from(chunks)
	);
	let plugin = plugin_save_time(side, &folder);
	let plain = loop_save_time(side, &folder);
	println!(
		"save: plugin chain {:.0} us, plain loops {:.0} us, ratio {:.3} ({:.1} us a chunk)",
		micros(plugin),
		micros(plain),
		plugin.as_secs_f64() / plain.as_secs_f64(),
		micros(plugin) / f64::from(chunks)
	);
	let without = idle_tick_time(&folder, false);
	let with = idle_tick_time(&folder, true);
	println!(
		"idle tick (no save asked for): without the plugin {without:.3} us, with it {with:.3} us, extra {:.3} us",
		with - without
	);
	let _ = fs::remove_dir_all(&folder);
}
