//! A save on the scheduler: the dirty chunk of a hand-built world is written back to its file, the rest of the file survives, and the
//! chunks that cannot be written are reported and stay dirty.

use std::fs;
use std::path::{Path, PathBuf};

use pz_entities::{App, Runner};
use pz_persistence::types::SkipReason;
use pz_persistence::{SavePlugin, SaveReport, SaveTrigger};
use pz_save::chunk::ChunkFile;
use pz_save::object::{Door, ObjectBody, ObjectKind};
use pz_stages::SimStage;
use pz_world::build::SaveOverlay;
use pz_world::ecs::resources::state_requests::{StateRequest, StateRequests};
use pz_world::view::ChunkPos;
use pz_world::{StateChange, Terrain, WorldPlugin};

mod support;

use support::{
	DOOR_HEALTH, DOOR_INDEX, FLOOR_SPRITE, chunk_file, door_square, flat_world, matching_file, tile,
};

const CHUNK: ChunkPos = (0, 0);

struct Scratch(PathBuf);

impl Scratch {
	fn new(name: &str) -> Scratch {
		let folder =
			std::env::temp_dir().join(format!("pzr_save_stage_{name}_{}", std::process::id()));
		let _ = fs::remove_dir_all(&folder);
		fs::create_dir_all(&folder).expect("scratch folder");
		Scratch(folder)
	}

	fn chunk_path(&self) -> PathBuf {
		self.0.join("map/0/0.bin")
	}

	fn put_file(
		&self,
		file: &ChunkFile,
	) -> Vec<u8> {
		let bytes = file.encode().expect("encodes");
		fs::create_dir_all(self.chunk_path().parent().expect("parent")).expect("map folder");
		fs::write(self.chunk_path(), &bytes).expect("chunk file");
		bytes
	}
}

impl Drop for Scratch {
	fn drop(&mut self) {
		let _ = fs::remove_dir_all(&self.0);
	}
}

fn app(folder: &Path) -> Runner {
	let mut problems = Vec::new();
	let save = SaveOverlay::open(folder, Path::new(""), &mut problems).expect("the folder opens");
	let mut app = App::new(&SimStage::ALL);
	app.add_plugin(WorldPlugin::with_terrain(Terrain::new(flat_world(1))));
	app.add_plugin(SavePlugin::over(save));
	app.finish().expect("the plugins plan")
}

fn open_the_door(runner: &mut Runner) {
	runner.resources.write::<StateRequests>().expect("requests").0.push(StateRequest {
		pos: door_square(CHUNK),
		index: DOOR_INDEX,
		change: StateChange::Open {
			keys: vec![],
		},
	});
	runner.tick();
}

fn save_now(runner: &mut Runner) {
	runner.resources.write::<SaveTrigger>().expect("trigger").request();
	runner.tick();
}

fn chunk_is_dirty(runner: &Runner) -> bool {
	let terrain = runner.resources.read::<Terrain>().expect("terrain");
	terrain.view().chunk(CHUNK).expect("loaded").is_dirty()
}

fn saved_door(folder: &Path) -> Door {
	let mut problems = Vec::new();
	let overlay = SaveOverlay::open(folder, Path::new(""), &mut problems).expect("opens");
	let file = overlay.read_chunk(CHUNK).expect("a file").expect("decodes");
	let objects =
		&file.columns.iter().flat_map(|c| &c.squares).next().expect("a square").square.objects;
	match &objects[DOOR_INDEX].body {
		ObjectBody::Tile(tile) => match &tile.kind {
			ObjectKind::Door(door) => door.clone(),
			other => panic!("not a door: {other:?}"),
		},
		other => panic!("not a tile: {other:?}"),
	}
}

#[test]
fn an_opened_door_is_written_back_and_the_rest_of_the_record_survives() {
	let scratch = Scratch::new("opened");
	scratch.put_file(&matching_file());
	let mut runner = app(&scratch.0);
	open_the_door(&mut runner);
	assert!(chunk_is_dirty(&runner), "the edit made the chunk dirty");

	save_now(&mut runner);

	let door = saved_door(&scratch.0);
	assert!(door.open, "the file shows the door open");
	assert_eq!(door.health, DOOR_HEALTH, "what the world does not hold is kept");
	assert!(!chunk_is_dirty(&runner), "the chunk is on disk");
	let report = runner.resources.read::<SaveReport>().expect("report");
	assert_eq!((report.saves, report.written.as_slice()), (1, &[CHUNK][..]));
	assert!(report.skipped.is_empty());
}

#[test]
fn a_save_with_nothing_dirty_writes_nothing() {
	let scratch = Scratch::new("clean");
	let before = scratch.put_file(&matching_file());
	let mut runner = app(&scratch.0);

	save_now(&mut runner);

	assert_eq!(fs::read(scratch.chunk_path()).expect("file"), before);
	let report = runner.resources.read::<SaveReport>().expect("report");
	assert_eq!(report.saves, 1);
	assert!(report.written.is_empty() && report.unchanged.is_empty() && report.skipped.is_empty());
}

#[test]
fn no_save_runs_until_one_is_asked_for() {
	let scratch = Scratch::new("quiet");
	scratch.put_file(&matching_file());
	let mut runner = app(&scratch.0);
	open_the_door(&mut runner);

	runner.tick();

	assert_eq!(runner.resources.read::<SaveReport>().expect("report").saves, 0);
	assert!(chunk_is_dirty(&runner));
}

#[test]
fn a_timed_save_runs_after_its_interval() {
	let scratch = Scratch::new("timed");
	scratch.put_file(&matching_file());
	let mut problems = Vec::new();
	let save = SaveOverlay::open(&scratch.0, Path::new(""), &mut problems).expect("opens");
	let mut app = App::new(&SimStage::ALL);
	app.add_plugin(WorldPlugin::with_terrain(Terrain::new(flat_world(1))));
	app.add_plugin(SavePlugin::over(save).every(3));
	let mut runner = app.finish().expect("plans");
	open_the_door(&mut runner);

	for _ in 0..4 {
		runner.tick();
	}

	assert_eq!(runner.resources.read::<SaveReport>().expect("report").saves, 1);
	assert!(saved_door(&scratch.0).open);
}

#[test]
fn a_chunk_with_no_file_is_reported_and_stays_dirty() {
	let scratch = Scratch::new("nofile");
	let mut runner = app(&scratch.0);
	open_the_door(&mut runner);

	save_now(&mut runner);

	let report = runner.resources.read::<SaveReport>().expect("report");
	assert_eq!(report.skipped.len(), 1);
	assert_eq!(report.skipped[0].reason, SkipReason::NoFile);
	drop(report);
	assert!(chunk_is_dirty(&runner));
	assert!(!scratch.chunk_path().exists());
}

#[test]
fn a_chunk_whose_objects_no_longer_line_up_with_its_file_is_left_as_it_was() {
	let scratch = Scratch::new("differs");
	let before = scratch.put_file(&chunk_file(vec![tile(FLOOR_SPRITE, ObjectKind::Plain)]));
	let mut runner = app(&scratch.0);
	open_the_door(&mut runner);

	save_now(&mut runner);

	assert_eq!(fs::read(scratch.chunk_path()).expect("file"), before);
	let report = runner.resources.read::<SaveReport>().expect("report");
	assert!(matches!(
		report.skipped[0].reason,
		SkipReason::ObjectsDiffer {
			saved: 1,
			world: 2,
			..
		}
	));
	drop(report);
	assert!(chunk_is_dirty(&runner));
}
