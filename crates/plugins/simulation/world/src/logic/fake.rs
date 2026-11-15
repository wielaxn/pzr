//! `FlatWorld`: a world built by hand in memory, for the tests of every rule that reads the world (sight, cut-away walls, light).
//!
//! Tests describe the tiles they need by name, flags and properties, and put the objects they want on the squares they
//! want. Nothing here reads an install.

use std::collections::HashMap;

use crate::objects::ObjectKind;
use crate::types::Entities;
use pz_core::WorldSeed;
use pz_data_maps::testing::{folder, header_bytes, room};
use pz_data_maps::{Building, MetaGrid, Room};
use pz_data_tiles::Sprite;

use crate::edit::{AppliedEdits, ChangeLog, EditTrail, EditableWorld, WorldCommands, WorldEditor};
use crate::erosion::ErosionSetup;
use crate::rooms::{BuildingRooms, ListedBuildings, RoomIndex};
use crate::terrain::{Chunk, ChunkOrigin, ChunkStore, ObjectData, ObjectFlags};
use crate::tiles::TileCatalog;
use crate::view::{
	BuildingId, CellInfo, CellPos, CellRect, ChunkIter, ChunkPos, ChunkRef, ErosionStatus,
	LoadReport, ReleaseReport, RoomId, SquareArea, SquarePos, WorldLoad, WorldRevision, WorldSetup,
	WorldView,
};
use std::path::Path;

/// The map setting a flat world reports.
const FLAT_MAP_SETTING: &str = "FlatWorld";

/// A tile for a test: its name, the flags and the properties its definition sets. Ids are given in the order of the list.
pub fn flat_catalog(tiles: &[(&str, &[&str], &[&str])]) -> TileCatalog {
	let typed: Vec<_> =
		tiles.iter().map(|(name, flags, properties)| (*name, None, *flags, *properties)).collect();
	flat_catalog_with_types(&typed)
}

/// A tile for a test with a value for each property: name, flags, (property, value) pairs. Ids are given in the order of the list.
pub type ValuedTile<'a> = (&'a str, &'a [&'a str], &'a [(&'a str, &'a str)]);

/// Like [`flat_catalog`], with the value of each property (a door's leaf number, a sound name).
pub fn flat_catalog_with_values(tiles: &[ValuedTile<'_>]) -> TileCatalog {
	let definitions: HashMap<String, Sprite> = tiles
		.iter()
		.zip(1..)
		.map(|((name, flags, properties), id)| {
			let mut sprite = Sprite::for_tile(name, id);
			for flag in *flags {
				sprite.set_flag(flag);
			}
			for (key, value) in *properties {
				sprite.properties.insert((*key).to_owned(), (*value).to_owned());
			}
			((*name).to_owned(), sprite)
		})
		.collect();
	TileCatalog::from_definitions(definitions)
}

/// A tile for a test with its object type: name, object type name (`Some("stairsTW")`; `None` for no type), flags, properties.
pub type TypedTile<'a> = (&'a str, Option<&'a str>, &'a [&'a str], &'a [&'a str]);

/// Like [`flat_catalog`], with the object type name of each tile.
pub fn flat_catalog_with_types(tiles: &[TypedTile<'_>]) -> TileCatalog {
	let definitions: HashMap<String, Sprite> = tiles
		.iter()
		.zip(1..)
		.map(|((name, object_type, flags, properties), id)| {
			let mut sprite = Sprite::for_tile(name, id);
			sprite.object_type = object_type.and_then(pz_data_tiles::object_type_index);
			for flag in *flags {
				sprite.set_flag(flag);
			}
			for property in *properties {
				sprite.properties.insert((*property).to_owned(), String::new());
			}
			((*name).to_owned(), sprite)
		})
		.collect();
	TileCatalog::from_definitions(definitions)
}

/// An object to put on a square of a flat world.
#[derive(Debug, Clone)]
pub struct FlatObject {
	pub sprite: String,
	pub kind: ObjectKind,
	pub attached: Vec<String>,
	pub special: bool,
}

impl FlatObject {
	/// A plain object showing the named sprite.
	pub fn plain(sprite: &str) -> FlatObject {
		FlatObject {
			sprite: sprite.to_owned(),
			kind: ObjectKind::Plain,
			attached: Vec::new(),
			special: false,
		}
	}

	/// An object of a kind (a door, a window, a curtain are also in the square's special list).
	pub fn of_kind(
		sprite: &str,
		kind: ObjectKind,
	) -> FlatObject {
		FlatObject {
			kind,
			special: kind.is_special(),
			..FlatObject::plain(sprite)
		}
	}

	pub fn with_attached(
		mut self,
		attached: &[&str],
	) -> FlatObject {
		self.attached = attached.iter().map(|name| (*name).to_owned()).collect();
		self
	}
}

/// A world made of the squares a test puts into it.
pub struct FlatWorld {
	seed: WorldSeed,
	setup: WorldSetup,
	tiles: TileCatalog,
	rooms: RoomIndex,
	chunks: ChunkStore,
	erosion: ErosionStatus,
	problems: Vec<String>,
	trail: EditTrail,
}

impl FlatWorld {
	/// An empty world over a tile catalog.
	pub fn new(tiles: TileCatalog) -> FlatWorld {
		FlatWorld {
			seed: WorldSeed::default(),
			setup: WorldSetup {
				map_setting: FLAT_MAP_SETTING.to_owned(),
				erosion: ErosionSetup::default_in(Path::new("")),
			},
			tiles,
			rooms: RoomIndex::new(MetaGrid::load(Vec::new())),
			chunks: ChunkStore::new(),
			erosion: ErosionStatus::Unavailable {
				reason: "a flat world has no erosion".to_owned(),
			},
			problems: Vec::new(),
			trail: EditTrail::default(),
		}
	}

	/// Gives the world rooms, each in a building of its own: a name, a level and rectangles `[x, y, width, height]` in squares (the squares
	/// of the cell at the map's origin, so below 300). The view's `room_at` and `room` read them.
	pub fn with_rooms(
		mut self,
		rooms: &[(&str, i32, Vec<[i32; 4]>)],
	) -> FlatWorld {
		let made: Vec<_> =
			rooms.iter().map(|(name, level, rects)| room(name, *level, rects.clone())).collect();
		let buildings: Vec<Vec<i32>> = (0..rooms.len() as i32).map(|number| vec![number]).collect();
		let levels = rooms.iter().map(|(_, level, _)| *level);
		let span = (levels.clone().min().unwrap_or(0), levels.max().unwrap_or(0));
		let header = header_bytes(&[], span, &made, &buildings, 0);
		let header_file = ("0_0.lotheader".to_owned(), header);
		self.rooms = RoomIndex::new(MetaGrid::load(vec![folder("FlatWorld", vec![header_file])]));
		self
	}

	/// Puts a square with these objects, in this order, at a position. A name the catalog does not know is added without a
	/// definition. The chunk is made when it is the first square in it.
	pub fn with_square(
		mut self,
		pos: impl Into<SquarePos>,
		objects: &[FlatObject],
	) -> FlatWorld {
		self.put_square(pos.into(), objects);
		self
	}

	/// Gives a square a room id (it reads back through `SquareRef::room`). Does nothing for a square that does not exist.
	pub fn with_room(
		mut self,
		pos: impl Into<SquarePos>,
		room: RoomId,
	) -> FlatWorld {
		let pos = pos.into();
		if let Some(chunk) = self.chunks.get_mut(pos.chunk()) {
			chunk.set_room(pos.local(), pos.z, Some(room));
		}
		self
	}

	fn put_square(
		&mut self,
		pos: SquarePos,
		objects: &[FlatObject],
	) {
		let objects: Vec<ObjectData> = objects.iter().map(|o| self.object_data(o)).collect();
		let chunk_pos = pos.chunk();
		if !self.chunks.contains(chunk_pos) {
			self.chunks.insert(Chunk::new(chunk_pos, ChunkOrigin::Created));
		}
		if let Some(chunk) = self.chunks.get_mut(chunk_pos) {
			chunk.insert_square(pos.local(), pos.z, None, &objects, &self.tiles);
		}
		self.trail.count_without_log();
	}

	fn object_data(
		&mut self,
		object: &FlatObject,
	) -> ObjectData {
		ObjectData {
			sprite: self.tiles.intern(&object.sprite),
			kind: object.kind,
			flags: ObjectFlags::special_if(object.special),
			attached: object.attached.iter().map(|name| self.tiles.intern(name)).collect(),
		}
	}
}

impl WorldView for FlatWorld {
	fn seed(&self) -> &WorldSeed {
		&self.seed
	}

	fn setup(&self) -> &WorldSetup {
		&self.setup
	}

	fn revision(&self) -> WorldRevision {
		self.trail.revision()
	}

	fn tiles(&self) -> &TileCatalog {
		&self.tiles
	}

	fn chunk(
		&self,
		pos: ChunkPos,
	) -> Option<ChunkRef<'_>> {
		self.chunks.get(pos).map(ChunkRef::new)
	}

	fn is_loaded(
		&self,
		pos: ChunkPos,
	) -> bool {
		self.chunks.contains(pos)
	}

	fn loaded_chunks(&self) -> ChunkIter<'_> {
		ChunkIter {
			chunks: self.chunks.iter(),
		}
	}

	fn room_at(
		&self,
		pos: SquarePos,
	) -> Option<&Room> {
		self.rooms.room_at(pos)
	}

	fn outside_area_at(
		&self,
		pos: SquarePos,
	) -> Option<&Room> {
		self.rooms.outside_area_at(pos)
	}

	fn room(
		&self,
		id: RoomId,
	) -> Option<&Room> {
		self.rooms.room(id)
	}

	fn is_roof_fixed(
		&self,
		id: RoomId,
	) -> bool {
		self.trail.roof_is_fixed(id)
	}

	fn building_of_room(
		&self,
		id: RoomId,
	) -> Option<BuildingId> {
		self.rooms.building_of_room(id)
	}

	fn building(
		&self,
		id: BuildingId,
	) -> &Building {
		self.rooms.building(id)
	}

	fn rooms_of_building(
		&self,
		id: BuildingId,
	) -> BuildingRooms<'_> {
		self.rooms.rooms_of_building(id)
	}

	fn listed_buildings(&self) -> ListedBuildings<'_> {
		self.rooms.listed_buildings()
	}

	fn cell(
		&self,
		pos: CellPos,
	) -> Option<CellInfo> {
		self.rooms.cell(pos)
	}

	fn map_bounds(&self) -> CellRect {
		self.rooms.map_bounds()
	}

	fn erosion(&self) -> &ErosionStatus {
		&self.erosion
	}

	fn problems(&self) -> &[String] {
		&self.problems
	}
}

impl FlatWorld {
	/// An editor that changes this world at once. `entities` is where promoted objects live.
	pub fn editor<'a>(
		&'a mut self,
		entities: &'a mut Entities,
	) -> WorldEditor<'a> {
		WorldEditor::new(&mut self.chunks, &self.tiles, &mut self.trail, entities)
	}
}

impl EditableWorld for FlatWorld {
	fn apply(
		&mut self,
		commands: &mut WorldCommands,
		entities: &mut Entities,
	) -> AppliedEdits {
		self.editor(entities).apply_all(commands)
	}

	fn take_changes(&mut self) -> ChangeLog {
		self.trail.take_log()
	}

	fn mark_chunk_saved(
		&mut self,
		pos: ChunkPos,
	) -> bool {
		let Some(chunk) = self.chunks.get_mut(pos) else {
			return false;
		};
		chunk.dirty = false;
		true
	}
}

impl WorldLoad for FlatWorld {
	/// A flat world is exactly what was put into it: nothing is made.
	fn ensure_area(
		&mut self,
		_area: SquareArea,
	) -> LoadReport {
		LoadReport::default()
	}

	fn has_chunk_limit(&self) -> bool {
		false
	}

	/// A flat world keeps every chunk.
	fn release_unreferenced(
		&mut self,
		_keep: &[SquareArea],
	) -> ReleaseReport {
		ReleaseReport::default()
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::view::LocalPos;
	use crate::SquareFlags;

	/// Tiles of the vision.md V1 and cutaway.md Terms cases: (name, flags, properties).
	fn catalog() -> TileCatalog {
		flat_catalog(&[
			("floor_0", &["solidfloor"], &[]),
			("wall_n_0", &["collideN", "cutN"], &["WallN"]),
			("wall_w_0", &["collideW", "cutW"], &["WallW"]),
			("door_n_0", &["collideN", "doorN", "cutN"], &["DoorWallN"]),
			("glass_n_0", &["collideN", "transparentN", "cutN"], &["WallNTrans"]),
			("crate_0", &["solid"], &[]),
			("curtain_0", &[], &[]),
			("sprite_x", &[], &[]),
		])
	}

	fn read_all_dyn(
		world: &dyn WorldView,
		pos: SquarePos,
	) -> usize {
		world.square(pos).map_or(0, |square| square.object_count())
	}

	#[test]
	fn the_objects_of_a_square_keep_their_list_order_and_their_attached_sprites() {
		let world = FlatWorld::new(catalog()).with_square(
			(10, 20, 0),
			&[
				FlatObject::plain("floor_0").with_attached(&["sprite_x"]),
				FlatObject::plain("crate_0"),
				FlatObject::of_kind("door_n_0", ObjectKind::Door),
			],
		);
		let square = world.square((10, 20, 0).into()).expect("the square exists");
		let names: Vec<&str> =
			square.objects().map(|object| world.tiles().name(object.sprite())).collect();
		assert_eq!(names, ["floor_0", "crate_0", "door_n_0"]);
		let floor = square.object(0).expect("first object");
		assert_eq!(world.tiles().name(floor.attached()[0]), "sprite_x");
		assert_eq!(square.object_count(), 3);
		assert_eq!(square.object(3).map(|_| ()), None);
		assert_eq!(read_all_dyn(&world, (10, 20, 0).into()), 3);
	}

	#[test]
	fn the_special_list_holds_the_doors_windows_and_curtains_in_list_order() {
		let world = FlatWorld::new(catalog()).with_square(
			(1, 1, 0),
			&[
				FlatObject::of_kind("curtain_0", ObjectKind::Curtain),
				FlatObject::plain("crate_0"),
				FlatObject::of_kind("door_n_0", ObjectKind::Door),
			],
		);
		let square = world.square((1, 1, 0).into()).expect("the square exists");
		let kinds: Vec<ObjectKind> = square.special_objects().map(|o| o.kind()).collect();
		assert_eq!(kinds, [ObjectKind::Curtain, ObjectKind::Door]);
	}

	#[test]
	fn square_agrees_with_chunk_then_square_also_below_zero_and_on_other_levels() {
		let world = FlatWorld::new(catalog())
			.with_square((-1, -1, 0), &[FlatObject::plain("floor_0")])
			.with_square((8, 7, -1), &[FlatObject::plain("crate_0")])
			.with_square((8, 7, 2), &[FlatObject::plain("floor_0")]);
		for pos in [(-1, -1, 0), (8, 7, -1), (8, 7, 2)] {
			let pos = SquarePos::from(pos);
			let direct = world.square(pos).expect("exists");
			let through_chunk = world
				.chunk(pos.chunk())
				.and_then(|chunk| chunk.square(pos.local(), pos.z))
				.expect("exists");
			assert_eq!(direct.pos(), pos);
			assert_eq!(through_chunk.pos(), pos);
			assert_eq!(
				direct.object(0).map(|o| o.sprite()),
				through_chunk.object(0).map(|o| o.sprite())
			);
		}
		assert!(world.square((8, 7, 0).into()).is_none(), "no square on that level");
		assert!(world.square((100, 100, 0).into()).is_none(), "chunk not made");
		assert_eq!(world.chunk((1, 0)).expect("made").levels(), -1..=2);
	}

	#[test]
	fn squares_of_a_level_come_row_by_row_and_chunks_in_row_order() {
		let world = FlatWorld::new(catalog())
			.with_square((17, 1, 0), &[FlatObject::plain("floor_0")])
			.with_square((6, 9, 0), &[FlatObject::plain("floor_0")])
			.with_square((1, 3, 0), &[FlatObject::plain("floor_0")])
			.with_square((4, 3, 0), &[FlatObject::plain("floor_0")])
			.with_square((0, 2, 0), &[FlatObject::plain("floor_0")]);
		let chunks: Vec<ChunkPos> = world.loaded_chunks().map(|chunk| chunk.pos()).collect();
		assert_eq!(chunks, [(0, 0), (2, 0), (0, 1)]);
		let origin = world.chunk((0, 0)).expect("made");
		let squares: Vec<(i32, i32)> =
			origin.squares(0).map(|square| (square.pos().x, square.pos().y)).collect();
		assert_eq!(squares, [(0, 2), (1, 3), (4, 3)]);
		assert!(world.is_loaded((0, 1)) && !world.is_loaded((5, 5)));
	}

	#[test]
	fn v1_flags_of_a_wall_square_a_door_square_and_a_see_through_wall_square() {
		let world = FlatWorld::new(catalog())
			.with_square((0, 0, 0), &[FlatObject::plain("floor_0"), FlatObject::plain("wall_n_0")])
			.with_square(
				(1, 0, 0),
				&[FlatObject::plain("floor_0"), FlatObject::of_kind("door_n_0", ObjectKind::Door)],
			)
			.with_square((2, 0, 0), &[FlatObject::plain("floor_0"), FlatObject::plain("glass_n_0")])
			.with_square((3, 0, 0), &[FlatObject::plain("crate_0")]);
		let flags = |x| world.square((x, 0, 0).into()).expect("exists").flags();
		assert!(flags(0).has(SquareFlags::NORTH_WALL) && flags(0).has(SquareFlags::SOLID_FLOOR));
		assert!(!flags(0).has(SquareFlags::WEST_WALL));
		assert!(!flags(1).has(SquareFlags::NORTH_WALL) && flags(1).has(SquareFlags::HAS_DOOR));
		assert!(!flags(2).has(SquareFlags::NORTH_WALL));
		assert!(flags(3).has(SquareFlags::SOLID) && !flags(3).has(SquareFlags::SOLID_FLOOR));
	}

	#[test]
	fn cutaway_terms_flags_of_a_wall_run_a_west_wall_and_a_square_with_no_wall() {
		let world = FlatWorld::new(catalog())
			.with_square((0, 0, 0), &[FlatObject::plain("wall_n_0")])
			.with_square((0, 1, 0), &[FlatObject::plain("wall_w_0")])
			.with_square((0, 2, 0), &[FlatObject::plain("floor_0")]);
		let flags = |y| world.square((0, y, 0).into()).expect("exists").flags();
		assert!(
			flags(0).has(SquareFlags::NORTH_WALL_LIKE)
				&& !flags(0).has(SquareFlags::WEST_WALL_LIKE)
		);
		assert!(
			flags(1).has(SquareFlags::WEST_WALL_LIKE)
				&& !flags(1).has(SquareFlags::NORTH_WALL_LIKE)
		);
		assert!(
			!flags(2).has(SquareFlags::NORTH_WALL_LIKE)
				&& !flags(2).has(SquareFlags::WEST_WALL_LIKE)
		);
	}

	#[test]
	fn a_column_with_a_floor_above_ground_is_not_open_to_the_sky() {
		let world = FlatWorld::new(catalog())
			.with_square((2, 3, 0), &[FlatObject::plain("floor_0")])
			.with_square((2, 3, 1), &[FlatObject::plain("floor_0")])
			.with_square((4, 3, 0), &[FlatObject::plain("floor_0")]);
		let chunk = world.chunk((0, 0)).expect("made");
		assert!(!chunk.sky_open(LocalPos::new(2, 3).expect("inside")));
		assert!(chunk.sky_open(LocalPos::new(4, 3).expect("inside")));
	}

	#[test]
	fn a_flat_world_makes_nothing_on_request_and_reports_the_default_object_states() {
		let mut world = FlatWorld::new(catalog()).with_square(
			(0, 0, 0),
			&[
				FlatObject::of_kind("door_n_0", ObjectKind::Door),
				FlatObject::of_kind("curtain_0", ObjectKind::Curtain),
				FlatObject::plain("crate_0"),
			],
		);
		assert_eq!(world.ensure_area(SquareArea::new((0, 0), (64, 64))), LoadReport::default());
		assert_eq!(world.loaded_chunks().count(), 1);
		let square = world.square((0, 0, 0).into()).expect("exists");
		let states: Vec<_> = square.objects().map(|o| world.object_state(o)).collect();
		use crate::view::ObjectState;
		assert_eq!(
			states,
			[
				ObjectState::Door(crate::object_state::DoorState::unlocked(false)),
				ObjectState::Curtain {
					open: true
				},
				ObjectState::Plain
			]
		);
	}

	#[test]
	fn a_room_id_on_a_square_reads_back_and_the_world_reports_its_seed_and_no_erosion() {
		let world = FlatWorld::new(catalog())
			.with_square((0, 0, 0), &[FlatObject::plain("floor_0")])
			.with_room((0, 0, 0), RoomId(42));
		assert_eq!(world.square((0, 0, 0).into()).and_then(|s| s.room()), Some(RoomId(42)));
		assert_eq!(world.seed().text(), "pzr");
		assert!(matches!(world.erosion(), ErosionStatus::Unavailable { .. }));
		assert_eq!(world.map_bounds().low, world.map_bounds().high);
		assert!(world.revision() > WorldRevision::default());
	}
}
