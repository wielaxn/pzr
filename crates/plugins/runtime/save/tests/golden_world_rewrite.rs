//! A world loaded from a golden save is written back, by the save plugin's own systems and their run conditions, to the bytes of the
//! files it was loaded from: the object lists of the world line up with the saved ones, the sprites map back to the saved ids, and
//! nothing the world does not hold is lost.
//!
//! The chunks are made by the world plugin's systems from a demand for each saved chunk. Every chunk is then made dirty by an edit that
//! changes nothing (an object's sprite set to the sprite it has), so that a save visits it. The save runs in a copy of the golden
//! folder, so a difference could never overwrite a golden file.
//!
//! Skipped, with a message, when the install or the golden worlds are not on this machine.

use std::fs;
use std::path::{Path, PathBuf};

use pz_entities::{App, Runner};
use pz_persistence::{SavePlugin, SaveReport, SaveTrigger};
use pz_probe_kit::config::{oracle_install, repo_root};
use pz_stages::SimStage;
use pz_world::build::SaveOverlay;
use pz_world::ecs::resources::chunk_demand::ChunkDemand;
use pz_world::edit::{WorldCommands, WorldEdit};
use pz_world::view::ChunkPos;
use pz_world::{
	ErosionSetup, SquareArea, Terrain, WorldBuilder, WorldPlugin, WorldRecipe, WorldSeed,
};

const GOLDEN_SAVES: &str = ".local/golden/save";
const SAVED_WORLDS: [&str; 3] = ["s1", "s2", "s2a"];
const SEED: &str = "pzr";
/// The chunk files of the three worlds (spec `spec/save/chunk-files.md`): the lower bound this test must have rewritten.
const GOLDEN_CHUNK_FILES: usize = 1_344;
const CHUNK_SIDE: i32 = 8;
/// How many failing chunks a failure message lists.
const SHOWN_FAILURES: usize = 5;

fn erosion_off() -> ErosionSetup {
	let mut setup = ErosionSetup::default_in(&repo_root());
	setup.draw_table = PathBuf::from("/nonexistent/draw-table.bin");
	setup
}

/// Every chunk position the save has a file for.
fn saved_chunks(folder: &Path) -> Vec<(i32, i32)> {
	let mut found = Vec::new();
	for column in fs::read_dir(folder.join("map")).expect("the map folder").flatten() {
		let Ok(cx) = column.file_name().to_string_lossy().parse::<i32>() else {
			continue;
		};
		for row in fs::read_dir(column.path()).expect("a column folder").flatten() {
			let name = row.file_name().to_string_lossy().into_owned();
			if let Some(Ok(cy)) = name.strip_suffix(".bin").map(str::parse::<i32>) {
				found.push((cx, cy));
			}
		}
	}
	found.sort_by_key(|&(cx, cy)| (cy, cx));
	found
}

/// Copies a folder and everything under it.
fn copy_folder(
	from: &Path,
	to: &Path,
) {
	fs::create_dir_all(to).expect("the copy's folder");
	for entry in fs::read_dir(from).expect("the folder").flatten() {
		let target = to.join(entry.file_name());
		if entry.file_type().expect("the entry's type").is_dir() {
			copy_folder(&entry.path(), &target);
		} else {
			fs::copy(entry.path(), target).expect("the file copies");
		}
	}
}

/// An app with the world built over the save folder and the save plugin over the same folder.
fn app_over(
	install: &Path,
	folder: &Path,
) -> Runner {
	let mut recipe = WorldRecipe::new(install, erosion_off());
	recipe.seed = WorldSeed::new(SEED);
	recipe.save = Some(folder.to_owned());
	let world = WorldBuilder::build(recipe).expect("the world builds");
	let mut problems = Vec::new();
	let save = SaveOverlay::open(folder, install, &mut problems).expect("the save opens");
	let mut app = App::new(&SimStage::ALL);
	app.add_plugin(WorldPlugin::with_terrain(Terrain::new(world)));
	app.add_plugin(SavePlugin::over(save));
	app.finish().expect("the plugins plan")
}

fn demand_chunks(
	runner: &mut Runner,
	chunks: &[ChunkPos],
) {
	let mut demand = runner.resources.write::<ChunkDemand>().expect("the demand");
	for &(cx, cy) in chunks {
		let low = (cx * CHUNK_SIDE, cy * CHUNK_SIDE);
		demand.areas.push(SquareArea::new(low, (low.0 + CHUNK_SIDE, low.1 + CHUNK_SIDE)));
	}
}

/// One edit per saved chunk that sets the sprite of its first object to the sprite it already has; the chunks with no object are left
/// out. Returns the chunks the edits touch.
fn touch_chunks_without_changing_them(
	runner: &Runner,
	chunks: &[ChunkPos],
) -> Vec<ChunkPos> {
	let terrain = runner.resources.read::<Terrain>().expect("the terrain");
	let view = terrain.view();
	let mut commands = runner.resources.write::<WorldCommands>().expect("the recorded edits");
	let mut touched = Vec::new();
	for &pos in chunks {
		let chunk = view.chunk(pos).expect("the demanded chunk is loaded");
		let first_object = chunk.levels().find_map(|z| {
			chunk.squares(z).find_map(|square| {
				square.objects().next().map(|object| (square.pos(), object.sprite()))
			})
		});
		if let Some((at, sprite)) = first_object {
			commands.record(WorldEdit::ReplaceSprite {
				pos: at,
				index: 0,
				sprite,
			});
			touched.push(pos);
		}
	}
	touched
}

/// Loads every saved chunk of the world in `folder` in the World stage, touches them, saves once and says how the save went.
fn save_untouched_world(
	install: &Path,
	folder: &Path,
	name: &str,
) -> (usize, Vec<String>) {
	let chunks = saved_chunks(folder);
	let mut runner = app_over(install, folder);
	demand_chunks(&mut runner, &chunks);
	runner.tick();
	let touched = touch_chunks_without_changing_them(&runner, &chunks);
	runner.resources.write::<SaveTrigger>().expect("the trigger").request();
	runner.tick();
	let report = runner.resources.read::<SaveReport>().expect("the report");
	assert_eq!(report.saves, 1, "{name}: the save ran");
	let mut failures: Vec<String> = Vec::new();
	failures
		.extend(report.written.iter().map(|pos| format!("{name} chunk {pos:?}: the bytes differ")));
	failures.extend(
		report.skipped.iter().map(|skip| format!("{name} chunk {:?}: {:?}", skip.pos, skip.reason)),
	);
	assert_eq!(
		report.unchanged.len() + failures.len(),
		touched.len(),
		"{name}: every touched chunk was visited by the save"
	);
	(report.unchanged.len(), failures)
}

#[test]
fn every_chunk_of_a_golden_world_is_written_back_to_its_own_bytes() {
	let Ok(install) = oracle_install() else {
		eprintln!("skipped: the install is not available");
		return;
	};
	let scratch = std::env::temp_dir().join(format!("pzr_golden_rewrite_{}", std::process::id()));
	let _ = fs::remove_dir_all(&scratch);
	let mut rewritten = 0;
	let mut failures = Vec::new();
	for name in SAVED_WORLDS {
		let golden = repo_root().join(GOLDEN_SAVES).join(name).join("world");
		if !golden.join("WorldDictionary.bin").is_file() {
			eprintln!("skipped: the golden world {name} is not on this machine");
			let _ = fs::remove_dir_all(&scratch);
			return;
		}
		let copy = scratch.join(name);
		copy_folder(&golden, &copy);
		let (unchanged, problems) = save_untouched_world(&install, &copy, name);
		rewritten += unchanged;
		failures.extend(problems);
	}
	let _ = fs::remove_dir_all(&scratch);
	println!(
		"{rewritten} chunk files written back to their own bytes, {} chunks differ",
		failures.len()
	);
	let shown: Vec<_> = failures.iter().take(SHOWN_FAILURES).collect();
	assert!(failures.is_empty(), "{} chunks differ, for example {shown:?}", failures.len());
	assert!(rewritten >= GOLDEN_CHUNK_FILES, "only {rewritten} chunks were rewritten");
}
