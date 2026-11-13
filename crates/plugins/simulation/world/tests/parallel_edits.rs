//! Edits of the squares recorded by a parallel step: the step reads the world through the terrain's view, each worker records its edits in
//! its own list, the lists are joined worker by worker, and the boundary step applies them. The result must not depend on how many
//! workers shared the work (`docs/design/time-and-determinism.md`, parallel rules).

use std::thread;

use pz_core::WorldRng;
use pz_core::hash::sha256_hex;
use pz_entities::{App, Plugin, PluginCtx, Res, ResMut, Runner};
use pz_stages::SimStage;
use pz_world::ecs::resources::refused_edits::RefusedEdits;
use pz_world::ecs::systems::apply_world_edits::apply_world_edits;
use pz_world::edit::{ListPlace, WorldCommands, WorldEdit, WorldEditError};
use pz_world::fake::{FlatObject, FlatWorld, flat_catalog};
use pz_world::terrain::{ObjectData, ObjectFlags};
use pz_world::{
	ChunkPos, DoorState, ObjectKind, ObjectState, SquarePos, Terrain, WorldPlugin, WorldView,
};

const CHUNKS_PER_SIDE: i32 = 8;
const CHUNK_SQUARES: i32 = 8;
const SQUARES_PER_CHUNK: [(i32, i32); 3] = [(0, 0), (3, 2), (7, 7)];
const TICKS: u64 = 3;
const WORKER_COUNTS: [usize; 2] = [4, 8];
/// The seed of the workers' random streams; a chunk's stream is the one numbered by its place in the loaded order.
const STREAM_SEED: u64 = 0x5eed;
const TILES: [(&str, &[&str], &[&str]); 3] =
	[("floor", &["solidfloor"], &[]), ("crate", &["solid"], &[]), ("plain", &[], &[])];

fn flat_world() -> FlatWorld {
	let mut flat = FlatWorld::new(flat_catalog(&TILES));
	for cy in 0..CHUNKS_PER_SIDE {
		for cx in 0..CHUNKS_PER_SIDE {
			for (x, y) in SQUARES_PER_CHUNK {
				let objects = [FlatObject::plain("floor"), FlatObject::plain("crate")];
				flat =
					flat.with_square((cx * CHUNK_SQUARES + x, cy * CHUNK_SQUARES + y, 0), &objects);
			}
		}
	}
	flat
}

/// What one worker records for one chunk: edits of its squares that depend on what the view shows, and one edit to the first
/// square of the chunk to the east, which another worker may be editing as well.
fn edits_for_chunk(
	view: &dyn WorldView,
	chunk: ChunkPos,
	rng: &mut WorldRng,
	out: &mut WorldCommands,
) {
	let Some(reader) = view.chunk(chunk) else {
		return;
	};
	let plain = view.tiles().id("plain").expect("a tile");
	for square in reader.squares(0) {
		let (pos, count) = (square.pos(), square.object_count());
		match rng.below(5) {
			0 => out.record(WorldEdit::PlaceObject {
				pos,
				at: ListPlace::Index(rng.below(count as u64 + 1) as usize),
				object: ObjectData {
					sprite: plain,
					kind: ObjectKind::Door,
					flags: ObjectFlags::NONE,
					attached: Box::default(),
				},
			}),
			1 if count > 0 => out.record(WorldEdit::RemoveObject {
				pos,
				index: rng.below(count as u64) as usize,
			}),
			2 if count > 0 => out.record(WorldEdit::Promote {
				pos,
				index: rng.below(count as u64) as usize,
			}),
			3 if count > 0 => out.record(WorldEdit::SetObjectState {
				pos,
				index: rng.below(count as u64) as usize,
				state: ObjectState::Door(DoorState::unlocked(rng.below(2) == 0)),
			}),
			_ => {}
		}
	}
	out.record(WorldEdit::AttachSprite {
		pos: SquarePos::new(
			(chunk.0 + 1) * CHUNK_SQUARES + SQUARES_PER_CHUNK[0].0,
			chunk.1 * CHUNK_SQUARES,
			0,
		),
		index: 0,
		sprite: plain,
	});
}

/// The number of threads the step spreads the chunks over, as a resource the system reads.
struct Workers(usize);

/// Spreads the chunks over the workers in consecutive pieces and joins the workers' lists in worker order.
fn record_edits_in_parallel(
	terrain: Res<Terrain>,
	workers: Res<Workers>,
	mut commands: ResMut<WorldCommands>,
) {
	let guard = terrain.view();
	let view: &(dyn WorldView + Sync) = &*guard;
	let chunks: Vec<ChunkPos> = view.loaded_chunks().map(|chunk| chunk.pos()).collect();
	let rngs: Vec<WorldRng> =
		(0..chunks.len() as u64).map(|i| WorldRng::for_stream(STREAM_SEED, i)).collect();
	let piece = chunks.len().div_ceil(workers.0);
	let mut lists: Vec<WorldCommands> = (0..workers.0).map(|_| WorldCommands::new()).collect();
	thread::scope(|scope| {
		for ((chunks, rngs), list) in chunks.chunks(piece).zip(rngs.chunks(piece)).zip(&mut lists) {
			scope.spawn(move || {
				for (&chunk, rng) in chunks.iter().zip(rngs) {
					let mut rng = rng.clone();
					edits_for_chunk(view, chunk, &mut rng, list);
				}
			});
		}
	});
	commands.merge_workers(&mut lists);
}

/// Puts the parallel step in the World stage, ahead of the system that applies the edits.
struct ParallelEditsPlugin(usize);

impl Plugin for ParallelEditsPlugin {
	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		ctx.resources.insert(Workers(self.0));
		ctx.add_system(SimStage::World, record_edits_in_parallel).before(apply_world_edits);
	}
}

/// A hash of everything the world says about its squares, entities included (a failure shows two hashes, not two pages).
fn digest(terrain: &Terrain) -> String {
	let view = terrain.view();
	let mut text = format!("revision {}\n", view.revision().0);
	for chunk in view.loaded_chunks() {
		for square in chunk.squares(0) {
			text += &format!("{} {:?}", square.pos(), square.flags().bits());
			for object in square.objects() {
				let entity = object.entity().map(|entity| entity.to_bits());
				text += &format!(
					" [{} {:?} {:?} {:?}]",
					object.sprite().0,
					object.kind(),
					object.attached(),
					entity
				);
			}
			text += "\n";
		}
	}
	sha256_hex(text.as_bytes())
}

struct Outcome {
	digest: String,
	changes: usize,
	refused: usize,
	entities: u32,
}

fn run_with(workers: usize) -> Outcome {
	let mut app = App::new(&SimStage::ALL);
	app.add_plugin(WorldPlugin::with_terrain(Terrain::new(flat_world())));
	app.add_plugin(ParallelEditsPlugin(workers));
	let mut runner = app.finish().expect("the plugins plan");
	for _ in 0..TICKS {
		runner.tick();
	}
	let mut terrain = runner.resources.write::<Terrain>().expect("terrain");
	let changes = terrain.take_changes().len();
	let digest = digest(&terrain);
	drop(terrain);
	let refused = runner.resources.write::<RefusedEdits>().expect("refused").take().len();
	Outcome {
		digest,
		changes,
		refused,
		entities: runner.world.len(),
	}
}

fn untouched_digest() -> String {
	digest(&Terrain::new(flat_world()))
}

#[test]
fn one_four_and_eight_workers_leave_the_same_squares_entities_and_log() {
	let one = run_with(1);
	assert!(one.changes > 200, "the run edits many squares: {}", one.changes);
	assert!(one.entities > 0, "some objects were promoted");
	assert!(
		one.refused > 0,
		"some recorded edits meet a list that changed under them and are refused"
	);
	assert_ne!(one.digest, untouched_digest(), "the run changed the world");
	for workers in WORKER_COUNTS {
		let other = run_with(workers);
		assert_eq!(other.digest, one.digest, "{workers} workers");
		assert_eq!(
			(other.changes, other.refused, other.entities),
			(one.changes, one.refused, one.entities),
			"{workers} workers"
		);
	}
}

#[test]
fn the_same_run_twice_gives_the_same_world() {
	assert_eq!(run_with(8).digest, run_with(8).digest);
}

fn empty_world_runner() -> Runner {
	let mut app = App::new(&SimStage::ALL);
	app.add_plugin(WorldPlugin::with_terrain(Terrain::new(FlatWorld::new(flat_catalog(&TILES)))));
	app.finish().expect("the world plugin plans")
}

#[test]
fn an_edit_of_a_square_in_ground_that_is_not_loaded_is_refused_not_lost() {
	let mut runner = empty_world_runner();
	runner.resources.write::<WorldCommands>().expect("edits").record(WorldEdit::CreateSquare {
		pos: SquarePos::new(1, 1, 0),
	});
	runner.tick();
	let mut refused = runner.resources.write::<RefusedEdits>().expect("refused");
	let taken = refused.take();
	assert_eq!(taken.len(), 1);
	assert_eq!(taken[0].error, WorldEditError::NotLoaded((0, 0)));
	assert!(refused.take().is_empty());
}
