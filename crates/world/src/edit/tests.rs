//! Tests of the editor: a model check against plain lists, the refusals, the sky-open fact, deferred edits and the log.

use std::collections::BTreeMap;

use pz_core::WorldRng;
use pz_entities::{Entities, Handle};

use super::*;
use crate::fake::{FlatObject, FlatWorld, flat_catalog};
use crate::object_state::DoorState;
use crate::objects::ObjectKind;
use crate::terrain::{ObjectData, ObjectFlags};
use crate::view::{ChunkPos, ObjectState, SpriteId, SquarePos, WorldView};

const FLOOR: &str = "floor";
const TILES: [(&str, &[&str], &[&str]); 4] = [
	(FLOOR, &["solidfloor"], &[]),
	("wall_n", &["collideN", "cutN"], &["WallN"]),
	("crate", &["solid"], &[]),
	("plain", &[], &[]),
];
const KINDS: [ObjectKind; 4] = [
	ObjectKind::Plain,
	ObjectKind::Door,
	ObjectKind::Curtain,
	ObjectKind::Tree,
];
const STATES: [ObjectState; 4] = [
	ObjectState::Plain,
	ObjectState::Door(DoorState::unlocked(true)),
	ObjectState::Door(DoorState::unlocked(false)),
	ObjectState::Curtain { open: false },
];
const LOWEST: i32 = -1;
const HIGHEST: i32 = 3;
/// The chunks the tests load: the four around the world's origin.
const CHUNKS: [ChunkPos; 4] = [(-1, -1), (0, -1), (-1, 0), (0, 0)];

fn world() -> FlatWorld {
	let mut world = FlatWorld::new(flat_catalog(&TILES));
	for (x, y) in [(-8, -8), (0, -8), (-8, 0), (0, 0)] {
		world = world.with_square((x, y, 0), &[]);
	}
	world
}

fn sprite(world: &FlatWorld, name: &str) -> SpriteId {
	world.tiles().id(name).expect("a tile of the catalog")
}

fn object(sprite: SpriteId, kind: ObjectKind) -> ObjectData {
	ObjectData {
		sprite,
		kind,
		flags: ObjectFlags::NONE,
		attached: Box::default(),
	}
}

/// An object of the model: what the world should hold, the entity it should have and the state it was last set to.
#[derive(Clone)]
struct Expected {
	data: ObjectData,
	entity: Option<Handle>,
	state: Option<ObjectState>,
}

struct Check {
	world: FlatWorld,
	entities: Entities,
	model: BTreeMap<SquarePos, Vec<Expected>>,
	rng: WorldRng,
	/// The revision each chunk should have, counted from the edits that succeeded.
	chunk_edits: BTreeMap<ChunkPos, u32>,
	/// How far the last edit raised the world revision.
	last_raised: u64,
}

impl Check {
	fn new(seed: u64) -> Check {
		let world = world();
		let model = [(-8, -8), (0, -8), (-8, 0), (0, 0)]
			.map(|(x, y)| (SquarePos::new(x, y, 0), Vec::new()))
			.into();
		Check {
			world,
			entities: Entities::new(),
			model,
			rng: WorldRng::from_seed(seed),
			chunk_edits: BTreeMap::new(),
			last_raised: 0,
		}
	}

	fn pick(&mut self, bound: usize) -> usize {
		self.rng.below(bound as u64) as usize
	}

	fn random_pos(&mut self) -> SquarePos {
		let (x, y) = (self.pick(16) as i32 - 8, self.pick(16) as i32 - 8);
		SquarePos::new(
			x,
			y,
			LOWEST + self.pick((HIGHEST - LOWEST + 1) as usize) as i32,
		)
	}

	fn random_sprite(&mut self) -> SpriteId {
		let name = TILES[self.pick(TILES.len())].0;
		sprite(&self.world, name)
	}

	fn random_object(&mut self) -> ObjectData {
		let mut data = object(self.random_sprite(), KINDS[self.pick(KINDS.len())]);
		data.attached = (0..self.pick(3)).map(|_| self.random_sprite()).collect();
		data
	}

	/// Runs one edit on the world; if it succeeded, the world revision rose and the chunk's revision with it.
	fn edit<T>(
		&mut self,
		pos: SquarePos,
		run: impl FnOnce(&mut WorldEditor<'_>) -> Result<T, WorldEditError>,
	) -> Result<T, WorldEditError> {
		let before = self.world.revision();
		let result = run(&mut self.world.editor(&mut self.entities));
		let raised = self.world.revision().0 - before.0;
		if result.is_err() {
			assert_eq!(raised, 0, "a refused edit changes nothing");
		}
		*self.chunk_edits.entry(pos.chunk()).or_default() += raised as u32;
		self.last_raised = raised;
		result
	}

	fn step(&mut self) {
		let pos = self.random_pos();
		if !self.model.contains_key(&pos) {
			assert_eq!(self.edit(pos, |e| e.create_square(pos)), Ok(()));
			self.model.insert(pos, Vec::new());
			return;
		}
		assert_eq!(
			self.edit(pos, |e| e.create_square(pos)),
			Err(WorldEditError::SquareExists(pos))
		);
		let len = self.model[&pos].len();
		let grow = if len < 4 { 60 } else { 35 };
		match self.pick(100) {
			roll if roll < grow => self.place(pos, len),
			roll if roll < 60 => self.remove(pos, len),
			roll if roll < 70 => self.replace_sprite(pos, len),
			roll if roll < 82 => self.attach(pos, len),
			roll if roll < 92 => self.promote(pos, len),
			_ => self.set_state(pos, len),
		}
	}

	fn place(&mut self, pos: SquarePos, len: usize) {
		let data = self.random_object();
		let (at, index) = match self.pick(3) {
			0 => (ListPlace::End, len),
			_ => {
				let index = self.pick(len + 1);
				(ListPlace::Index(index), index)
			}
		};
		let placed = self.edit(pos, |e| e.place_object(pos, at, &data));
		assert_eq!(placed, Ok(index));
		self.model.get_mut(&pos).expect("the square").insert(
			index,
			Expected {
				data,
				entity: None,
				state: None,
			},
		);
		let past_the_end = ListPlace::Index(len + 2);
		let refused = self.edit(pos, |e| {
			e.place_object(pos, past_the_end, &object(SpriteId(1), ObjectKind::Plain))
		});
		assert_eq!(
			refused,
			Err(WorldEditError::NoSuchObject {
				pos,
				index: len + 2
			})
		);
	}

	fn remove(&mut self, pos: SquarePos, len: usize) {
		if len == 0 {
			let refused = self.edit(pos, |e| e.remove_object(pos, 0));
			assert_eq!(refused, Err(WorldEditError::NoSuchObject { pos, index: 0 }));
			return;
		}
		let index = self.pick(len);
		let removed = self
			.edit(pos, |e| e.remove_object(pos, index))
			.expect("removed");
		let expected = self.model.get_mut(&pos).expect("the square").remove(index);
		assert_eq!(removed.object, expected.data);
		assert_eq!(removed.entity, expected.entity);
		if let Some(handle) = expected.entity {
			assert!(
				!self.entities.is_alive(handle),
				"the entity of a removed object is despawned"
			);
		}
	}

	fn replace_sprite(&mut self, pos: SquarePos, len: usize) {
		if len == 0 {
			return;
		}
		let (index, new) = (self.pick(len), self.random_sprite());
		assert_eq!(
			self.edit(pos, |e| e.replace_sprite(pos, index, new)),
			Ok(())
		);
		self.model.get_mut(&pos).expect("the square")[index]
			.data
			.sprite = new;
	}

	fn attach(&mut self, pos: SquarePos, len: usize) {
		if len == 0 {
			return;
		}
		let (index, new) = (self.pick(len), self.random_sprite());
		assert_eq!(self.edit(pos, |e| e.attach_sprite(pos, index, new)), Ok(()));
		let attached = &mut self.model.get_mut(&pos).expect("the square")[index]
			.data
			.attached;
		*attached = attached.iter().copied().chain([new]).collect();
	}

	fn promote(&mut self, pos: SquarePos, len: usize) {
		if len == 0 {
			return;
		}
		let index = self.pick(len);
		let handle = self.edit(pos, |e| e.promote(pos, index)).expect("promoted");
		let object = &mut self.model.get_mut(&pos).expect("the square")[index];
		let (kind, sprite) = (object.data.kind, object.data.sprite);
		let initial = ObjectState::initial_of(self.world.tiles(), kind, sprite);
		match object.entity {
			Some(known) => {
				assert_eq!(handle, known, "promoting twice gives the same entity");
				assert_eq!(self.last_raised, 0, "promoting twice is not an edit");
			}
			None => {
				assert_eq!(self.last_raised, 1);
				object.entity = Some(handle);
				object.state = Some(initial);
			}
		}
	}

	fn set_state(&mut self, pos: SquarePos, len: usize) {
		if len == 0 {
			return;
		}
		let (index, state) = (self.pick(len), STATES[self.pick(STATES.len())]);
		assert_eq!(
			self.edit(pos, |e| e.set_object_state(pos, index, state)),
			Ok(())
		);
		let handle = self
			.world
			.square(pos)
			.and_then(|square| square.object(index))
			.and_then(|object| object.entity())
			.expect("setting a state promotes the object");
		let object = &mut self.model.get_mut(&pos).expect("the square")[index];
		object.entity = Some(handle);
		object.state = Some(state);
	}

	/// Every square of the model against the world, read through the public calls only.
	fn assert_same(&self) {
		let mut promoted = 0;
		for (&pos, expected) in &self.model {
			let square = self.world.square(pos).expect("the square exists");
			assert_eq!(square.object_count(), expected.len(), "{pos}");
			let floor = self.world.tiles().id(FLOOR).expect("the floor tile");
			let has_floor = expected.iter().any(|o| o.data.sprite == floor);
			assert_eq!(
				square.flags().has(crate::SquareFlags::SOLID_FLOOR),
				has_floor,
				"{pos}"
			);
			for (index, want) in expected.iter().enumerate() {
				let got = square.object(index).expect("the object");
				assert_eq!(got.sprite(), want.data.sprite, "{pos} object {index}");
				assert_eq!(got.kind(), want.data.kind);
				assert_eq!(
					got.attached(),
					&want.data.attached[..],
					"{pos} object {index}"
				);
				assert_eq!(got.entity(), want.entity);
				let tiles = self.world.tiles();
				let initial = ObjectState::initial_of(tiles, want.data.kind, want.data.sprite);
				let wanted = want.state.unwrap_or(initial);
				assert_eq!(self.world.object_state(got), wanted, "{pos} object {index}");
				assert_eq!(
					entity_state_of(&self.entities, got),
					want.state,
					"the entity's copy of {pos} object {index}"
				);
				if let Some(handle) = want.entity {
					promoted += 1;
					assert_eq!(
						self.entities.get_by_handle::<PlacedAt>(handle).map(|p| p.0),
						Ok(pos)
					);
				}
			}
		}
		assert_eq!(
			self.entities.len() as usize,
			promoted,
			"one entity for each promoted object"
		);
		self.assert_sky_open();
	}

	/// A column is open to the sky when no square above ground has a floor in it (every column is outdoors in a flat world).
	fn assert_sky_open(&self) {
		let floor = self.world.tiles().id(FLOOR).expect("the floor tile");
		for x in -8..8 {
			for y in -8..8 {
				let covered = (1..=HIGHEST).any(|z| {
					self.model
						.get(&SquarePos::new(x, y, z))
						.is_some_and(|objects| objects.iter().any(|o| o.data.sprite == floor))
				});
				let chunk = self
					.world
					.chunk(SquarePos::new(x, y, 0).chunk())
					.expect("loaded");
				let local = SquarePos::new(x, y, 0).local();
				assert_eq!(chunk.sky_open(local), !covered, "column ({x}, {y})");
			}
		}
	}
}

#[test]
fn random_edits_agree_with_plain_lists_after_every_step() {
	for seed in 1..=3 {
		let mut check = Check::new(seed);
		for step in 0..2_500 {
			check.step();
			if step % 50 == 0 {
				check.assert_same();
			}
		}
		check.assert_same();
		assert!(!check.entities.is_empty(), "the run promoted some objects");
	}
}

#[test]
fn revisions_dirty_bits_and_the_log_follow_the_edits() {
	let mut check = Check::new(9);
	for chunk in CHUNKS {
		let chunk = check.world.chunk(chunk);
		assert!(
			chunk.is_some_and(|c| !c.is_dirty() && c.revision() == 0),
			"a built chunk is clean"
		);
	}
	for _ in 0..600 {
		check.step();
	}
	let revision = check.world.revision();
	for chunk in CHUNKS {
		let reader = check.world.chunk(chunk).expect("loaded");
		let edits = check.chunk_edits.get(&chunk).copied().unwrap_or(0);
		assert_eq!(reader.revision(), edits, "chunk {chunk:?}");
		assert_eq!(reader.is_dirty(), edits > 0);
	}
	let log = check.world.take_changes();
	assert_eq!(
		log.len() as u64,
		revision.0 - 4,
		"the four squares of the setup are not edits; every edit is logged once"
	);
	let revisions: Vec<u64> = log.iter().map(|change| change.revision.0).collect();
	assert!(revisions.windows(2).all(|pair| pair[1] == pair[0] + 1));
	assert_eq!(revisions.last().copied(), Some(revision.0));
	assert!(
		check.world.take_changes().is_empty(),
		"taking the log empties it"
	);
	assert_eq!(
		check.world.revision(),
		revision,
		"the revision goes on counting"
	);
}

#[test]
fn an_edit_that_cannot_be_made_is_refused_and_changes_nothing() {
	let mut world = world().with_square((3, 3, 0), &[FlatObject::plain("crate")]);
	let mut entities = Entities::new();
	let before = world.revision();
	let mut editor = world.editor(&mut entities);
	let far = SquarePos::new(500, 500, 0);
	assert_eq!(
		editor.create_square(far),
		Err(WorldEditError::NotLoaded(far.chunk()))
	);
	let tall = SquarePos::new(3, 3, 32);
	assert_eq!(
		editor.create_square(tall),
		Err(WorldEditError::LevelOutOfRange(tall))
	);
	let low = SquarePos::new(3, 3, -33);
	assert_eq!(
		editor.remove_object(low, 0),
		Err(WorldEditError::LevelOutOfRange(low))
	);
	let empty = SquarePos::new(4, 3, 0);
	assert_eq!(
		editor.promote(empty, 0),
		Err(WorldEditError::NoSuchSquare(empty))
	);
	let here = SquarePos::new(3, 3, 0);
	assert_eq!(
		editor.promote(here, 1),
		Err(WorldEditError::NoSuchObject {
			pos: here,
			index: 1
		})
	);
	assert_eq!(editor.revision(), before);
	assert!(world.take_changes().is_empty());
	assert_eq!(entities.len(), 0, "a refused promotion spawns nothing");
}

#[test]
fn a_floor_above_ground_closes_the_sky_over_its_column_and_taking_it_away_opens_it() {
	let mut world = world().with_square((2, 2, 0), &[]);
	let mut entities = Entities::new();
	let floor = sprite(&world, FLOOR);
	let wall = sprite(&world, "wall_n");
	let column = SquarePos::new(2, 2, 0).local();
	let open = |world: &FlatWorld| world.chunk((0, 0)).expect("loaded").sky_open(column);
	let (upstairs, attic) = (SquarePos::new(2, 2, 1), SquarePos::new(2, 2, 3));
	let mut editor = world.editor(&mut entities);
	editor.create_square(upstairs).expect("level 1");
	editor.create_square(attic).expect("level 3");
	editor
		.place_object(upstairs, ListPlace::End, &object(floor, ObjectKind::Plain))
		.expect("floor");
	editor
		.place_object(attic, ListPlace::End, &object(floor, ObjectKind::Plain))
		.expect("floor");
	assert!(!open(&world), "two floors above the column");
	let mut editor = world.editor(&mut entities);
	editor
		.remove_object(upstairs, 0)
		.expect("remove the floor of level 1");
	assert!(!open(&world), "the attic floor still covers it");
	let mut editor = world.editor(&mut entities);
	editor
		.replace_sprite(attic, 0, wall)
		.expect("a wall instead of the floor");
	assert!(open(&world), "no floor is left");
	let mut editor = world.editor(&mut entities);
	let ground = SquarePos::new(2, 2, 0);
	editor
		.place_object(ground, ListPlace::End, &object(floor, ObjectKind::Plain))
		.expect("floor");
	assert!(
		open(&world),
		"a floor on the ground does not roof the column"
	);
}

#[test]
fn a_promoted_object_keeps_its_place_and_its_sprites_and_its_record_is_used_again() {
	let mut world = world().with_square(
		(1, 1, 0),
		&[
			FlatObject::plain("crate"),
			FlatObject::of_kind("wall_n", ObjectKind::Door).with_attached(&["plain"]),
		],
	);
	let mut entities = Entities::new();
	let pos = SquarePos::new(1, 1, 0);
	let (wall, floor) = (sprite(&world, "wall_n"), sprite(&world, FLOOR));
	let mut editor = world.editor(&mut entities);
	let door = editor.promote(pos, 1).expect("promote the door");
	editor
		.attach_sprite(pos, 1, floor)
		.expect("attach after promotion");
	editor
		.place_object(pos, ListPlace::Index(0), &object(floor, ObjectKind::Plain))
		.expect("in front");
	let square = world.square(pos).expect("square");
	let moved = square.object(2).expect("the door moved back one place");
	assert_eq!(
		(moved.sprite(), moved.kind(), moved.entity()),
		(wall, ObjectKind::Door, Some(door))
	);
	assert_eq!(
		moved.attached().len(),
		2,
		"the sprites attached before and after the promotion"
	);
	assert_eq!(
		world.object_state(moved),
		ObjectState::Door(DoorState::unlocked(false))
	);
	assert_eq!(
		entity_state_of(&entities, moved),
		Some(ObjectState::Door(DoorState::unlocked(false)))
	);
	let mut editor = world.editor(&mut entities);
	let removed = editor.remove_object(pos, 2).expect("remove the door");
	assert_eq!(removed.entity, Some(door));
	assert!(!entities.is_alive(door));
	let mut editor = world.editor(&mut entities);
	let crate_entity = editor.promote(pos, 1).expect("promote the crate");
	assert_ne!(crate_entity, door);
}

#[test]
fn recorded_edits_apply_in_order_and_a_refused_one_does_not_stop_the_rest() {
	let mut world = world().with_square((1, 1, 0), &[]);
	let mut entities = Entities::new();
	let (pos, nowhere) = (SquarePos::new(1, 1, 0), SquarePos::new(900, 900, 0));
	let plain = sprite(&world, "plain");
	let mut commands = WorldCommands::new();
	for sprite_id in [plain, plain] {
		commands.record(WorldEdit::PlaceObject {
			pos,
			at: ListPlace::End,
			object: object(sprite_id, ObjectKind::Plain),
		});
	}
	commands.record(WorldEdit::RemoveObject {
		pos: nowhere,
		index: 0,
	});
	commands.record(WorldEdit::SetObjectState {
		pos,
		index: 1,
		state: ObjectState::Door(DoorState::unlocked(true)),
	});
	let done = world.apply(&mut commands, &mut entities);
	assert_eq!(done.applied, 3);
	assert_eq!(done.refused.len(), 1);
	assert_eq!(done.refused[0].number, 2);
	assert_eq!(
		done.refused[0].error,
		WorldEditError::NotLoaded(nowhere.chunk())
	);
	assert!(commands.is_empty(), "applying empties the list");
	let object = world
		.square(pos)
		.and_then(|s| s.object(1))
		.expect("the second object");
	assert_eq!(
		world.object_state(object),
		ObjectState::Door(DoorState::unlocked(true))
	);
	let log = world.take_changes();
	let kinds: Vec<ChangeKind> = log.iter().map(|change| change.kind).collect();
	assert_eq!(
		kinds,
		[
			ChangeKind::ObjectsChanged,
			ChangeKind::ObjectsChanged,
			ChangeKind::ObjectPromoted,
			ChangeKind::StateChanged
		]
	);
	assert_eq!(log.squares(), [pos]);
}

#[test]
fn workers_lists_join_worker_by_worker_in_the_order_made() {
	let pos = SquarePos::new(0, 0, 0);
	let make = |index: usize| WorldEdit::Promote { pos, index };
	let mut workers: Vec<WorldCommands> = (0..3).map(|_| WorldCommands::new()).collect();
	for (worker, indices) in [[5, 6], [1, 2], [9, 0]].iter().enumerate() {
		for &index in indices {
			workers[worker].record(make(index));
		}
	}
	let mut joined = WorldCommands::new();
	joined.record(make(100));
	joined.merge_workers(&mut workers);
	let order: Vec<usize> = joined
		.edits()
		.iter()
		.filter_map(|edit| match edit {
			WorldEdit::Promote { index, .. } => Some(*index),
			_ => None,
		})
		.collect();
	assert_eq!(order, [100, 5, 6, 1, 2, 9, 0]);
	assert!(workers.iter().all(WorldCommands::is_empty));
}
