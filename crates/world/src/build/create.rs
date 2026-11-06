//! Making one chunk: the map files' squares and objects, erosion on level 0, then packing into the world's storage
//! (`docs/design/world.md` section 3.4, "Per chunk").
//!
//! The chunk is what the map files give, with the placed basements' stamps written into it (spec map-extras.md B8) before
//! erosion dresses level 0 (the order the spec text gives; design section 7, question 10).

use std::collections::HashMap;

use crate::objects::{CreatedChunk, MapObject, TileSprites, create_chunk};
use pz_data_maps::MetaGrid;
use pz_data_maps::grid::CHUNK_SQUARES;
use pz_data_tiles::object_type_index;
use pz_erosion::chunk::ChunkSquare;
use pz_erosion::square::{SquareErosion, SquareObject};

use super::basements::PlacedBasements;
use super::overlay::SaveOverlay;
use crate::erosion::Erosion;
use crate::objects::ObjectKind;
use crate::terrain::exterior::{columns_under_a_floor, is_exterior};
use crate::terrain::{Chunk, ChunkOrigin, ObjectData, ObjectFlags, column_bit};
use crate::tiles::TileCatalog;
use crate::view::{ChunkPos, Level, LocalPos, RoomId, SpriteId, SquarePos};

/// The level erosion dresses (erosion.md R10).
const GROUND_LEVEL: Level = 0;

/// The squares of level 0 whose objects erosion changed, by place in the chunk.
type ErodedSquares = HashMap<(u8, u8), Vec<ObjectData>>;

/// What making one chunk gave.
pub(crate) struct MadeChunk {
	pub chunk: Chunk,
	pub problems: Vec<String>,
}

/// The per-chunk part of building a world: it holds what chunk making keeps between chunks (erosion's plant picture cycle).
pub struct ChunkSource {
	erosion: Erosion,
	basements: PlacedBasements,
	/// The save whose chunk files replace making a chunk, when the world was built over one.
	save: Option<SaveOverlay>,
}

impl ChunkSource {
	pub(crate) fn new(
		erosion: Erosion,
		basements: PlacedBasements,
		save: Option<SaveOverlay>,
	) -> ChunkSource {
		ChunkSource {
			erosion,
			basements,
			save,
		}
	}

	/// The save the world reads chunks from, if any.
	pub(crate) fn save(&self) -> Option<&SaveOverlay> {
		self.save.as_ref()
	}

	pub(crate) fn basements(&self) -> &PlacedBasements {
		&self.basements
	}

	pub(crate) fn erosion(&self) -> &Erosion {
		&self.erosion
	}

	/// The chunk at `pos`: the save's file for it when the world has a save that holds one, else made from the map.
	pub(crate) fn chunk(
		&mut self,
		grid: &MetaGrid,
		tiles: &mut TileCatalog,
		pos: ChunkPos,
	) -> MadeChunk {
		let saved = self
			.save
			.as_ref()
			.and_then(|save| save.load_chunk(grid, tiles, pos));
		match saved {
			Some(Ok(saved)) => saved,
			Some(Err(problem)) => {
				let mut made = self.make_chunk(grid, tiles, pos);
				made.problems.insert(
					0,
					format!("save: {problem}; the chunk is made from the map"),
				);
				made
			}
			None => self.make_chunk(grid, tiles, pos),
		}
	}

	/// Makes the chunk at `pos` from the map files, writes the placed stamps that reach it, and lets erosion dress its level 0
	/// squares.
	fn make_chunk(&mut self, grid: &MetaGrid, tiles: &mut TileCatalog, pos: ChunkPos) -> MadeChunk {
		let mut created = create_chunk(grid, &mut tiles.table_mut(), pos);
		self.basements
			.stamp_into(&mut created, &mut tiles.table_mut(), pos);
		let under_a_floor = columns_under_a_floor(tiles.table(), &created);
		let ground = ground_squares(grid, tiles.table(), &created, &under_a_floor, pos);
		let eroded = self.erode(&ground, &created, tiles, pos);
		let mut chunk = Chunk::new(pos, ChunkOrigin::Created);
		chunk.set_outdoor_columns(outdoor_columns(grid, pos));
		for (&(z, x, y), square) in &created.squares {
			let objects = match eroded.get(&(x, y)).filter(|_| z == GROUND_LEVEL) {
				Some(eroded) => eroded.clone(),
				None => square.objects.iter().map(map_object_data).collect(),
			};
			let place = LocalPos { x, y };
			let room = room_of_square(grid, place.in_chunk(pos, z));
			chunk.insert_square(place, z, room, &objects, tiles);
		}
		chunk.finish_loading();
		MadeChunk {
			chunk,
			problems: created.problems,
		}
	}

	/// Visits the ground squares once (erosion.md R10) and keeps the objects of those it changed.
	fn erode(
		&mut self,
		ground: &[ChunkSquare],
		created: &CreatedChunk,
		tiles: &mut TileCatalog,
		pos: ChunkPos,
	) -> ErodedSquares {
		let Some(result) = self.erosion.visit(pos, ground) else {
			return ErodedSquares::new();
		};
		let mut changed = ErodedSquares::new();
		for (square, eroded) in ground.iter().zip(&result.squares) {
			if eroded.record.is_none() {
				continue;
			}
			let place = local_place(square.x, square.y);
			if let Some(objects) = eroded_objects(created, tiles, place, eroded) {
				changed.insert(place, objects);
			}
		}
		changed
	}
}

/// A square's place inside its chunk, as map keys give it.
fn local_place(x: i32, y: i32) -> (u8, u8) {
	(
		x.rem_euclid(CHUNK_SQUARES) as u8,
		y.rem_euclid(CHUNK_SQUARES) as u8,
	)
}

/// The squares of level 0 that hold objects, as erosion wants them: rows (y) outer, columns (x) inner, which is the order the
/// plant picture cycle depends on (`spec/data/erosion.md` R38).
fn ground_squares(
	grid: &MetaGrid,
	table: &TileSprites,
	created: &CreatedChunk,
	under_a_floor: &std::collections::HashSet<(u8, u8)>,
	pos: ChunkPos,
) -> Vec<ChunkSquare> {
	let wall_type = object_type_index("wall");
	let mut squares: Vec<ChunkSquare> = created
		.squares
		.range((GROUND_LEVEL, 0, 0)..(GROUND_LEVEL + 1, 0, 0))
		.filter(|(_, square)| !square.objects.is_empty())
		.map(|(&(_, lx, ly), square)| {
			let (x, y) = (
				pos.0 * CHUNK_SQUARES + i32::from(lx),
				pos.1 * CHUNK_SQUARES + i32::from(ly),
			);
			ChunkSquare {
				x,
				y,
				objects: square
					.objects
					.iter()
					.map(|o| table.name(o.visible_sprite()).to_owned())
					.collect(),
				exterior: is_exterior(grid, under_a_floor, (x, y), (lx, ly)),
				holds_wall: square.objects.iter().any(|o| {
					wall_type.is_some() && table.sprite(o.visible_sprite()).object_type == wall_type
				}),
			}
		})
		.collect();
	squares.sort_by_key(|square| (square.y, square.x));
	squares
}

/// Which level 0 columns are outdoors, that is in no room, bit `y * 8 + x` (erosion.md R11). The chunk adds the other half of
/// "open to the sky" itself, from the floors of the squares it holds above ground level.
pub(super) fn outdoor_columns(grid: &MetaGrid, pos: ChunkPos) -> u64 {
	let mut mask = 0u64;
	for y in 0..CHUNK_SQUARES as u8 {
		for x in 0..CHUNK_SQUARES as u8 {
			let (square_x, square_y) = (
				pos.0 * CHUNK_SQUARES + i32::from(x),
				pos.1 * CHUNK_SQUARES + i32::from(y),
			);
			if grid.room_at(square_x, square_y, GROUND_LEVEL).is_none() {
				mask |= 1 << column_bit(LocalPos { x, y });
			}
		}
	}
	mask
}

/// The objects of an eroded square: the map's objects that stayed (attachments intact) and the objects erosion made, in the
/// list places erosion gave them. `None` when a stayed object cannot be found among the map's, which leaves the map's list.
fn eroded_objects(
	created: &CreatedChunk,
	tiles: &mut TileCatalog,
	(x, y): (u8, u8),
	eroded: &SquareErosion,
) -> Option<Vec<ObjectData>> {
	let originals = &created.squares.get(&(GROUND_LEVEL, x, y))?.objects;
	let mut remaining = originals.iter();
	let mut objects = Vec::with_capacity(eroded.objects.len());
	for object in &eroded.objects {
		match object {
			SquareObject::Map(name) => {
				let original = remaining
					.by_ref()
					.find(|o| tiles.table().name(o.visible_sprite()) == name)?;
				objects.push(map_object_data(original));
			}
			SquareObject::Erosion(made) => objects.push(ObjectData {
				sprite: tiles.intern(&made.picture),
				kind: ObjectKind::Plain,
				flags: ObjectFlags::FROM_EROSION,
				attached: made
					.attached
					.iter()
					.map(|name| tiles.intern(name))
					.collect(),
			}),
		}
	}
	Some(objects)
}

fn map_object_data(object: &MapObject) -> ObjectData {
	ObjectData {
		sprite: SpriteId(object.visible_sprite()),
		kind: object.kind,
		flags: ObjectFlags::special_if(object.special),
		attached: object.attached.iter().map(|&key| SpriteId(key)).collect(),
	}
}

/// The room a square is in, by the meta grid after placement (map-files R4).
pub(super) fn room_of_square(grid: &MetaGrid, at: SquarePos) -> Option<RoomId> {
	grid.room_at(at.x, at.y, at.z).map(|room| RoomId(room.id))
}
