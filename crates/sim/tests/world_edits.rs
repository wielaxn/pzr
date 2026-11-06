//! Edits of the squares recorded by a parallel phase: the phase reads the world through the context's view, each worker records its
//! edits in its own list, the lists are joined worker by worker, and the phase boundary applies them. The result must not depend
//! on how many workers shared the work (`docs/design/time-and-determinism.md`, parallel rules).

use std::thread;

use pz_core::hash::sha256_hex;
use pz_core::{GameTime, WorldRng};
use pz_sim::{HookPoint, Phase, PhaseContext, SimMode, World, WorldConfig, WorldSetup};
use pz_world::edit::{ListPlace, WorldCommands, WorldEdit};
use pz_world::fake::{FlatObject, FlatWorld, flat_catalog};
use pz_world::terrain::{ObjectData, ObjectFlags};
use pz_world::{ChunkPos, DoorState, ObjectKind, ObjectState, SquarePos, WorldView};

const CHUNKS_PER_SIDE: i32 = 8;
const SQUARES_PER_CHUNK: [(i32, i32); 3] = [(0, 0), (3, 2), (7, 7)];
const TICKS: u64 = 3;
const TILES: [(&str, &[&str], &[&str]); 3] = [
	("floor", &["solidfloor"], &[]),
	("crate", &["solid"], &[]),
	("plain", &[], &[]),
];

fn flat_world() -> FlatWorld {
	let mut flat = FlatWorld::new(flat_catalog(&TILES));
	for cy in 0..CHUNKS_PER_SIDE {
		for cx in 0..CHUNKS_PER_SIDE {
			for (x, y) in SQUARES_PER_CHUNK {
				let objects = [FlatObject::plain("floor"), FlatObject::plain("crate")];
				flat = flat.with_square((cx * 8 + x, cy * 8 + y, 0), &objects);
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
		pos: SquarePos::new((chunk.0 + 1) * 8 + SQUARES_PER_CHUNK[0].0, chunk.1 * 8, 0),
		index: 0,
		sprite: plain,
	});
}

/// A phase that spreads the chunks over `workers` threads in consecutive pieces and joins the workers' lists in worker order.
fn parallel_edit_phase(ctx: &mut PhaseContext<'_>, workers: usize) {
	let view = ctx.world_view;
	let chunks: Vec<ChunkPos> = view.loaded_chunks().map(|chunk| chunk.pos()).collect();
	let rngs: Vec<WorldRng> = (0..chunks.len() as u64)
		.map(|i| ctx.worker_rng(i))
		.collect();
	let piece = chunks.len().div_ceil(workers);
	let mut lists: Vec<WorldCommands> = (0..workers).map(|_| WorldCommands::new()).collect();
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
	ctx.world_commands.merge_workers(&mut lists);
}

/// A hash of everything the world says about its squares, entities included (a failure shows two hashes, not two pages).
fn digest(world: &World) -> String {
	let view = world.terrain();
	let mut text = format!("revision {}\n", view.revision().0);
	for chunk in view.loaded_chunks() {
		for square in chunk.squares(0) {
			text += &format!("{} {:?}", square.pos(), square.flags().bits());
			for object in square.objects() {
				let entity = object.entity().map(|handle| handle.to_raw());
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

fn new_world() -> World {
	World::with_setup(
		WorldConfig {
			mode: SimMode::Server,
			seed: 7,
			start_time: GameTime::default(),
		},
		WorldSetup {
			terrain: Some(Box::new(flat_world())),
			..WorldSetup::default()
		},
	)
}

fn run_with(workers: usize) -> Outcome {
	let mut world = new_world();
	world.on(
		HookPoint::AfterPhase(Phase::World),
		Box::new(move |ctx| parallel_edit_phase(ctx, workers)),
	);
	world.run_ticks(TICKS);
	let changes = world.take_terrain_changes();
	Outcome {
		digest: digest(&world),
		changes: changes.len(),
		refused: world.take_refused_terrain_edits().len(),
		entities: world.entities().len(),
	}
}

#[test]
fn one_four_and_eight_workers_leave_the_same_squares_entities_and_log() {
	let one = run_with(1);
	assert!(
		one.changes > 200,
		"the run edits many squares: {}",
		one.changes
	);
	assert!(one.entities > 0, "some objects were promoted");
	assert!(
		one.refused > 0,
		"some recorded edits meet a list that changed under them and are refused"
	);
	assert_ne!(
		one.digest,
		digest(&new_world()),
		"the run changed the world"
	);
	for workers in [4, 8] {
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

#[test]
fn a_world_with_no_terrain_given_has_an_empty_one_and_an_edit_of_it_is_refused_not_lost() {
	let mut world = World::new(WorldConfig {
		mode: SimMode::Server,
		seed: 1,
		start_time: GameTime::default(),
	});
	world.on(
		HookPoint::TickStart,
		Box::new(|ctx| {
			ctx.world_commands.record(WorldEdit::CreateSquare {
				pos: SquarePos::new(1, 1, 0),
			})
		}),
	);
	world.run_ticks(1);
	let refused = world.take_refused_terrain_edits();
	assert_eq!(refused.len(), 1);
	assert_eq!(
		refused[0].error,
		pz_world::edit::WorldEditError::NotLoaded((0, 0))
	);
	assert!(world.take_refused_terrain_edits().is_empty());
}
