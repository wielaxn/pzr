//! Model check of the chunk storage (`docs/design/world.md` section 5, step W7): random squares, inserts, removals and sprite
//! changes are applied to a chunk and to a plain list of objects per square, and after every step, and again at the end, the two
//! must say the same about every square (objects in order, attached sprites, flags, room) through the public reading calls.

use crate::objects::ObjectKind;
use pz_core::WorldRng;

use super::{Chunk, ChunkOrigin, ObjectData, ObjectFlags, SquareFlags};
use crate::fake::flat_catalog;
use crate::tiles::TileCatalog;
use crate::view::{ChunkRef, Level, LocalPos, RoomId, SpriteId};

const LOWEST_LEVEL: Level = -2;
const LEVELS: usize = 6;
const SQUARES: usize = 64;
const ROOMS: i64 = 5;
/// Tiles: (name, flags, properties). They give the squares every kind of flag the storage has to keep.
const TILES: [(&str, &[&str], &[&str]); 13] = [
	("floor", &["solidfloor"], &[]),
	("wall_n", &["collideN", "cutN"], &["WallN"]),
	("wall_w", &["collideW", "cutW"], &["WallW"]),
	("door_n", &["collideN", "doorN", "cutN"], &["DoorWallN"]),
	("crate", &["solid"], &[]),
	("glass_w", &["collideW", "transparentW"], &["WallWTrans"]),
	("post", &["WallSE"], &[]),
	("plain", &[], &[]),
	(
		"glass_n",
		&["collideN", "transparentN", "cutN"],
		&["WallNTrans"],
	),
	("railing_n", &["collideN"], &[]),
	("window_n", &["transparentN"], &["WindowN"]),
	("bare_cut_n", &["cutN"], &[]),
	("post_w", &["WallSE", "cutW"], &[]),
];
const KINDS: [ObjectKind; 5] = [
	ObjectKind::Plain,
	ObjectKind::Door,
	ObjectKind::Window,
	ObjectKind::Curtain,
	ObjectKind::Tree,
];

/// A square of the model: its room and its objects in list order.
type ModelSquare = (Option<RoomId>, Vec<ObjectData>);

/// Squares as plain lists, indexed by level then `y * 8 + x`.
struct Model {
	squares: Vec<Vec<Option<ModelSquare>>>,
}

impl Model {
	fn new() -> Model {
		Model {
			squares: vec![vec![None; SQUARES]; LEVELS],
		}
	}
}

struct Check {
	tiles: TileCatalog,
	chunk: Chunk,
	model: Model,
	rng: WorldRng,
}

fn local_of(index: usize) -> LocalPos {
	LocalPos::new((index % 8) as u8, (index / 8) as u8).expect("inside the chunk")
}

impl Check {
	fn new(seed: u64) -> Check {
		Check {
			tiles: flat_catalog(&TILES),
			chunk: Chunk::new((4, 9), ChunkOrigin::Created),
			model: Model::new(),
			rng: WorldRng::from_seed(seed),
		}
	}

	fn pick(&mut self, bound: usize) -> usize {
		self.rng.below(bound as u64) as usize
	}

	fn random_sprite(&mut self) -> SpriteId {
		let tile = TILES[self.pick(TILES.len())].0;
		self.tiles.id(tile).expect("a catalog tile")
	}

	fn random_object(&mut self) -> ObjectData {
		let sprite = self.random_sprite();
		let attached: Vec<SpriteId> = (0..self.pick(4)).map(|_| self.random_sprite()).collect();
		let mut flags = ObjectFlags::NONE;
		if self.pick(4) == 0 {
			flags = flags.with(ObjectFlags::SPECIAL);
		}
		if self.pick(5) == 0 {
			flags = flags.with(ObjectFlags::FROM_EROSION);
		}
		ObjectData {
			sprite,
			kind: KINDS[self.pick(KINDS.len())],
			flags,
			attached: attached.into(),
		}
	}

	fn random_place(&mut self) -> (usize, usize) {
		(self.pick(LEVELS), self.pick(SQUARES))
	}

	fn level_of(level: usize) -> Level {
		LOWEST_LEVEL + level as Level
	}

	/// One random step; `grow` is the share of steps out of 100 that add an object rather than remove one.
	fn step(&mut self, grow: usize) {
		let (level, index) = self.random_place();
		let (z, local) = (Check::level_of(level), local_of(index));
		let exists = self.model.squares[level][index].is_some();
		if !exists || self.pick(40) == 0 {
			self.make_square(level, index);
			return;
		}
		let (_, objects) = self.model.squares[level][index]
			.as_mut()
			.expect("checked above");
		let len = objects.len();
		match self.pick(100) {
			roll if roll < grow => {
				let place = self.pick(len + 1);
				let object = self.random_object();
				assert!(
					self.chunk
						.insert_object(local, z, place, &object, &self.tiles)
				);
				self.model_objects(level, index).insert(place, object);
			}
			roll if roll < 94 && len > 0 => {
				let place = self.pick(len);
				let removed = self.chunk.remove_object(local, z, place, &self.tiles);
				assert_eq!(
					removed,
					Some(self.model_objects(level, index).remove(place))
				);
			}
			roll if roll < 94 => {}
			_ if len > 0 => {
				let place = self.pick(len);
				let sprite = self.random_sprite();
				assert!(
					self.chunk
						.set_object_sprite(local, z, place, sprite, &self.tiles)
				);
				self.model_objects(level, index)[place].sprite = sprite;
			}
			_ => {}
		}
	}

	fn model_objects(&mut self, level: usize, index: usize) -> &mut Vec<ObjectData> {
		&mut self.model.squares[level][index]
			.as_mut()
			.expect("the square exists")
			.1
	}

	fn make_square(&mut self, level: usize, index: usize) {
		let count = self.pick(4);
		let objects: Vec<ObjectData> = (0..count).map(|_| self.random_object()).collect();
		let room = (self.pick(3) != 0).then(|| RoomId(self.pick(ROOMS as usize) as i64 + 1000));
		let z = Check::level_of(level);
		self.chunk
			.insert_square(local_of(index), z, room, &objects, &self.tiles);
		self.model.squares[level][index] = Some((room, objects));
	}

	/// Every square of the model against the chunk read through `ChunkRef`, and the walk order of each level.
	fn assert_same(&self) {
		let reader = ChunkRef::new(&self.chunk);
		for level in 0..LEVELS {
			let z = Check::level_of(level);
			let mut expected_walk = Vec::new();
			for index in 0..SQUARES {
				let local = local_of(index);
				let square = reader.square(local, z);
				let Some((room, objects)) = &self.model.squares[level][index] else {
					assert!(
						square.is_none(),
						"level {z} square {index} should not exist"
					);
					continue;
				};
				expected_walk.push(index);
				let square = square.expect("the square exists in the chunk");
				assert_eq!(square.room(), *room);
				assert_eq!(square.object_count(), objects.len());
				assert_eq!(square.flags(), flags_of_model(&self.tiles, objects));
				assert_wall_bits_equal_the_plain_rule(&self.tiles, objects, square.flags());
				let read: Vec<ObjectData> = square
					.objects()
					.map(|object| ObjectData {
						sprite: object.sprite(),
						kind: object.kind(),
						flags: object.flags(),
						attached: object.attached().into(),
					})
					.collect();
				assert_eq!(&read, objects, "level {z} square {index}");
				assert_eq!(self.chunk.objects_at(local, z).as_ref(), Some(objects));
			}
			let walk: Vec<usize> = reader
				.squares(z)
				.map(|square| {
					let local = square.pos().local();
					usize::from(local.y) * 8 + usize::from(local.x)
				})
				.collect();
			assert_eq!(walk, expected_walk, "level {z} walks row by row");
		}
	}
}

fn flags_of_model(tiles: &TileCatalog, objects: &[ObjectData]) -> SquareFlags {
	SquareFlags::of_objects(
		objects
			.iter()
			.map(|object| (tiles.facts(object.sprite), object.kind)),
	)
}

/// The tile definition (flags, properties) of an object's sprite, read from `TILES` by name.
fn tile_of(
	tiles: &TileCatalog,
	object: &ObjectData,
) -> (&'static [&'static str], &'static [&'static str]) {
	let name = tiles.name(object.sprite);
	let (_, flags, properties) = TILES
		.iter()
		.find(|tile| tile.0 == name)
		.expect("a tile of TILES");
	(flags, properties)
}

/// The wall bits written out plainly from the tile flags and properties by name, with no help from the facts cache
/// (`spec/render/vision.md` V31, `spec/render/cutaway.md` C26): `(blocks, wall_like)` of the edge named by `edge` ('N' or 'W').
fn plain_edge(tiles: &TileCatalog, objects: &[ObjectData], edge: char) -> (bool, bool) {
	let flag = |kind: &str| format!("{kind}{edge}");
	let wall_like_properties: [&str; 4] = if edge == 'N' {
		["WallN", "WallNW", "DoorWallN", "WindowN"]
	} else {
		["WallW", "WallNW", "DoorWallW", "WindowW"]
	};
	let tiles_of: Vec<_> = objects
		.iter()
		.map(|object| tile_of(tiles, object))
		.collect();
	let all_flags = |name: &str| tiles_of.iter().any(|(flags, _)| flags.contains(&name));
	let strips = tiles_of.iter().any(|(flags, _)| {
		flags.contains(&flag("cut").as_str())
			&& !flags.contains(&flag("transparent").as_str())
			&& !flags.contains(&"WallSE")
	});
	let transparent = all_flags(&flag("transparent")) && !strips;
	let blocks = all_flags(&flag("collide")) && !transparent && !all_flags(&flag("door"));
	let has_cut_piece = tiles_of
		.iter()
		.any(|(flags, _)| flags.contains(&flag("cut").as_str()) && !flags.contains(&"WallSE"));
	let has_property = tiles_of
		.iter()
		.any(|(_, properties)| properties.iter().any(|p| wall_like_properties.contains(p)));
	(blocks, has_cut_piece && has_property)
}

fn assert_wall_bits_equal_the_plain_rule(
	tiles: &TileCatalog,
	objects: &[ObjectData],
	flags: SquareFlags,
) {
	let (north_blocks, north_like) = plain_edge(tiles, objects, 'N');
	let (west_blocks, west_like) = plain_edge(tiles, objects, 'W');
	assert_eq!(flags.has(SquareFlags::NORTH_WALL), north_blocks);
	assert_eq!(flags.has(SquareFlags::WEST_WALL), west_blocks);
	assert_eq!(flags.has(SquareFlags::NORTH_WALL_LIKE), north_like);
	assert_eq!(flags.has(SquareFlags::WEST_WALL_LIKE), west_like);
}

#[test]
fn random_squares_and_edits_agree_with_a_plain_list_per_square_after_every_step() {
	for seed in 1..=4 {
		let mut check = Check::new(seed);
		// Grow, churn at a steady size, then shrink: lists cross several room sizes and rooms are used again.
		for (steps, grow) in [(600, 80), (1_200, 47), (600, 20)] {
			for _ in 0..steps {
				check.step(grow);
				check.assert_same();
			}
		}
		check.chunk.finish_loading();
		check.assert_same();
	}
}

#[test]
fn a_list_of_hundreds_of_objects_grows_through_every_room_size_and_keeps_its_order() {
	let mut check = Check::new(99);
	check.make_square(1, 9);
	let (z, local) = (Check::level_of(1), local_of(9));
	for count in 0..700 {
		let object = check.random_object();
		let place = check.pick(count + 1);
		assert!(
			check
				.chunk
				.insert_object(local, z, place, &object, &check.tiles)
		);
		check.model_objects(1, 9).insert(place, object);
	}
	check.assert_same();
}

impl Check {
	/// An object goes in and another comes out of the same busy square: the population does not change.
	fn swap_one(&mut self) {
		let (level, index) = self.random_place();
		let (z, local) = (Check::level_of(level), local_of(index));
		let Some((_, objects)) = &self.model.squares[level][index] else {
			return;
		};
		if objects.is_empty() {
			return;
		}
		let len = objects.len();
		let (put, take) = (self.pick(len + 1), self.pick(len));
		let object = self.random_object();
		assert!(
			self.chunk
				.insert_object(local, z, put, &object, &self.tiles)
		);
		self.model_objects(level, index).insert(put, object);
		let removed = self.chunk.remove_object(local, z, take, &self.tiles);
		assert_eq!(removed, Some(self.model_objects(level, index).remove(take)));
	}
}

#[test]
fn steady_churn_reuses_the_rooms_it_leaves_instead_of_growing_the_arena() {
	let mut check = Check::new(7);
	for _ in 0..3_000 {
		check.step(80);
	}
	for _ in 0..4_000 {
		check.swap_one();
	}
	let settled = check.chunk.arena.handed_out();
	for _ in 0..40_000 {
		check.swap_one();
	}
	check.assert_same();
	let after = check.chunk.arena.handed_out();
	assert!(
		after <= settled + settled / 8,
		"the arena grew from {settled} to {after} elements under steady churn"
	);
}

#[test]
fn an_edit_raises_the_revision_and_building_a_chunk_does_not() {
	let mut check = Check::new(3);
	check.make_square(0, 0);
	assert_eq!(check.chunk.revision, 0);
	let object = check.random_object();
	assert!(
		check
			.chunk
			.insert_object(local_of(0), Check::level_of(0), 0, &object, &check.tiles)
	);
	assert_eq!(check.chunk.revision, 1);
	assert!(
		!check
			.chunk
			.insert_object(local_of(1), Check::level_of(0), 0, &object, &check.tiles)
	);
	assert!(
		!check
			.chunk
			.insert_object(local_of(0), Check::level_of(0), 5, &object, &check.tiles)
	);
	assert_eq!(
		check
			.chunk
			.remove_object(local_of(0), Check::level_of(0), 3, &check.tiles),
		None
	);
	assert_eq!(check.chunk.revision, 1, "refused edits change nothing");
}
