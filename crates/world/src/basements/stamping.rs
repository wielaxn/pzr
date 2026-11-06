//! Stamping placed basements and access stamps into a chunk that is created for the first time (spec
//! map-extras.md B8).
//!
//! The chunk is first made from the map files ([`create_chunk`](crate::objects::create_chunk)); then every
//! placement that reaches the chunk, in file order, writes the part of its stamp that lies in the chunk.

use std::borrow::Cow;
use std::collections::HashMap;

use crate::objects::{CreatedChunk, SpriteKey, SquareObjects, TileSprites};
use pz_data_maps::basements::Placement;
use pz_data_maps::basements::stamp::{
	KEEP_FLOORS, KEEP_OTHER_OBJECTS, KEEP_WALLS, Stamp, StampSquare,
};
use pz_data_maps::grid::{CHUNK_SQUARES, ChunkPos};
use pz_data_tiles::{flag_index, object_type_index};

/// B8: the flags that make an object a wall.
const WALL_FLAGS: [&str; 4] = ["WallW", "WallN", "WallNW", "WallSE"];
const FLOOR_FLAG: &str = "solidfloor";
/// B8e: the object types of stairs, and the property of a sloped surface.
const STAIR_TYPES: [&str; 6] = [
	"stairsTN", "stairsMN", "stairsBN", "stairsTW", "stairsMW", "stairsBW",
];
const SLOPED_SURFACE_PROPERTY: &str = "SlopedSurfaceDirection";
/// B8: a placement reaches a chunk when its box, one square wider to the east and south, overlaps it.
const REACH_EAST_SOUTH: i64 = 1;

/// A stamp with its squares found by position, as chunk stamping reads it. It borrows the stamp or owns it (a world keeps
/// the stamps it placed for as long as it makes chunks).
#[derive(Debug, Clone)]
pub struct StampTiles<'a> {
	stamp: Cow<'a, Stamp>,
	/// Where each square of the stamp is in `stamp.squares`, by position from the corner and level from the lowest.
	by_position: HashMap<(i32, i32, i32), usize>,
}

impl<'a> StampTiles<'a> {
	pub fn new(stamp: &'a Stamp) -> StampTiles<'a> {
		StampTiles::from_cow(Cow::Borrowed(stamp))
	}

	/// The same for a stamp the result keeps.
	pub fn owned(stamp: Stamp) -> StampTiles<'static> {
		StampTiles::from_cow(Cow::Owned(stamp))
	}

	fn from_cow(stamp: Cow<'a, Stamp>) -> StampTiles<'a> {
		let by_position = stamp
			.squares
			.iter()
			.enumerate()
			.map(|(index, s)| ((s.x, s.y, s.level), index))
			.collect();
		StampTiles { stamp, by_position }
	}

	/// The stamp these squares are read from.
	pub fn stamp(&self) -> &Stamp {
		&self.stamp
	}

	/// The square at a position from the stamp's corner and a level from its lowest.
	fn square(&self, x: i32, y: i32, level: i32) -> Option<&StampSquare> {
		let index = *self.by_position.get(&(x, y, level))?;
		self.stamp.squares.get(index)
	}

	fn width(&self) -> i64 {
		i64::from(self.stamp.width_chunks) * i64::from(CHUNK_SQUARES)
	}

	fn height(&self) -> i64 {
		i64::from(self.stamp.height_chunks) * i64::from(CHUNK_SQUARES)
	}
}

/// The flag and type numbers the keep rules read, looked up once.
struct KeepRules {
	floor: usize,
	walls: [usize; 4],
	stairs: [usize; 6],
}

impl KeepRules {
	fn look_up() -> KeepRules {
		let flag = |name| flag_index(name).unwrap_or(usize::MAX);
		let kind = |name| object_type_index(name).unwrap_or(usize::MAX);
		KeepRules {
			floor: flag(FLOOR_FLAG),
			walls: WALL_FLAGS.map(flag),
			stairs: STAIR_TYPES.map(kind),
		}
	}

	fn is_floor(&self, sprites: &TileSprites, sprite: SpriteKey) -> bool {
		sprites.has(sprite, self.floor)
	}

	fn is_wall(&self, sprites: &TileSprites, sprite: SpriteKey) -> bool {
		self.walls.iter().any(|&flag| sprites.has(sprite, flag))
	}

	/// B8c: an object stays when the mask keeps its kind: bit 1 floors, bit 2 walls, bit 4 everything else.
	fn keeps(&self, sprites: &TileSprites, sprite: SpriteKey, mask: i32) -> bool {
		let floor = self.is_floor(sprites, sprite);
		let wall = self.is_wall(sprites, sprite);
		(mask & KEEP_FLOORS != 0 && floor)
			|| (mask & KEEP_WALLS != 0 && wall)
			|| (mask & KEEP_OTHER_OBJECTS != 0 && !floor && !wall)
	}

	/// B8e: stairs or a sloped surface.
	fn has_stairs_or_slope(&self, sprites: &TileSprites, square: &SquareObjects) -> bool {
		square.objects.iter().any(|object| {
			let sprite = object.sprite;
			self.stairs
				.iter()
				.any(|&kind| sprites.is_type(sprite, kind))
				|| sprites
					.property(sprite, SLOPED_SURFACE_PROPERTY)
					.is_some_and(|value| !value.is_empty())
		})
	}
}

/// B8: writes every placement that reaches the chunk, in the order given, into the chunk. `stamp_named` gives the
/// stamp of a placement. A tile name the sprite table lacks places nothing and is reported in the chunk's
/// problems.
pub fn stamp_chunk<'a>(
	created: &mut CreatedChunk,
	sprites: &mut TileSprites,
	chunk: ChunkPos,
	placements: &[Placement],
	stamp_named: &dyn Fn(&Placement) -> Option<&'a StampTiles<'a>>,
) {
	let rules = KeepRules::look_up();
	for placement in placements.iter().filter(|p| reaches_chunk(p, chunk)) {
		if let Some(tiles) = stamp_named(placement) {
			stamp_placement(created, sprites, &rules, chunk, (placement, tiles));
		}
	}
}

/// B8: the placement's box, widened one square east and south by its stored size, overlaps the chunk.
fn reaches_chunk(placement: &Placement, (wx, wy): ChunkPos) -> bool {
	let side = i64::from(CHUNK_SQUARES);
	let (left, top) = (i64::from(wx) * side, i64::from(wy) * side);
	let reaches = |origin: i32, size: i32, low: i64| {
		i64::from(origin) + i64::from(size) + REACH_EAST_SOUTH > low
			&& i64::from(origin) < low + side
	};
	reaches(placement.x, placement.width, left) && reaches(placement.y, placement.height, top)
}

fn stamp_placement(
	created: &mut CreatedChunk,
	sprites: &mut TileSprites,
	rules: &KeepRules,
	(wx, wy): ChunkPos,
	(placement, tiles): (&Placement, &StampTiles<'_>),
) {
	let side = i64::from(CHUNK_SQUARES);
	let (left, top) = (i64::from(wx) * side, i64::from(wy) * side);
	let (corner_x, corner_y) = (i64::from(placement.x), i64::from(placement.y));
	// The stamp's own extent, not the stored size.
	let columns = left.max(corner_x)..(left + side).min(corner_x + tiles.width());
	let rows = top.max(corner_y)..(top + side).min(corner_y + tiles.height());
	for x in columns {
		for y in rows.clone() {
			let (Ok(from_corner_x), Ok(from_corner_y)) =
				(i32::try_from(x - corner_x), i32::try_from(y - corner_y))
			else {
				continue;
			};
			let in_chunk = ((x - left) as u8, (y - top) as u8);
			for level in 0..tiles.stamp.levels {
				if let Some(square) = tiles.square(from_corner_x, from_corner_y, level)
					&& !square.tiles.is_empty()
				{
					let place = (placement.z.saturating_add(level), in_chunk.0, in_chunk.1);
					stamp_square(created, sprites, rules, tiles.stamp(), (place, square));
				}
			}
			let top_level = placement.z.saturating_add(tiles.stamp.levels);
			remove_floor_above_stairs(created, sprites, rules, (top_level, in_chunk.0, in_chunk.1));
		}
	}
}

/// B8a to B8d: one square of the stamp: created if missing, kept objects by the mask, then the tiles placed.
fn stamp_square(
	created: &mut CreatedChunk,
	sprites: &mut TileSprites,
	rules: &KeepRules,
	stamp: &Stamp,
	(place, source): ((i32, u8, u8), &StampSquare),
) {
	let mut problems = Vec::new();
	let square = created.squares.entry(place).or_default();
	if source.keep_mask == 0 {
		square.objects.clear();
	} else {
		square
			.objects
			.retain(|o| rules.keeps(sprites, o.sprite, source.keep_mask));
	}
	for &index in &source.tiles {
		match stamp.tile_name(index).and_then(|name| sprites.key(name)) {
			Some(tile) => square.place_tile(sprites, tile),
			None => problems.push(format!(
				"Missing tile definition {}",
				stamp
					.tile_name(index)
					.unwrap_or("(not in the stamp's table)")
			)),
		}
	}
	square.apply_stack_replacements(sprites);
	created.problems.extend(problems);
}

/// B8e: the square one level above the stamp loses its first floor object when the square below it has stairs
/// or a sloped surface.
fn remove_floor_above_stairs(
	created: &mut CreatedChunk,
	sprites: &TileSprites,
	rules: &KeepRules,
	(above_level, x, y): (i32, u8, u8),
) {
	let Some(below_level) = above_level.checked_sub(1) else {
		return;
	};
	let steep = created
		.squares
		.get(&(below_level, x, y))
		.is_some_and(|below| rules.has_stairs_or_slope(sprites, below));
	if !steep {
		return;
	}
	if let Some(above) = created.squares.get_mut(&(above_level, x, y))
		&& let Some(floor) = above
			.objects
			.iter()
			.position(|o| rules.is_floor(sprites, o.sprite))
	{
		above.objects.remove(floor);
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::objects::SquareObjects;
	use pz_data_tiles::Sprite;

	fn sprite(
		name: &str,
		id: i32,
		kind: Option<&str>,
		flags: &[&str],
		props: &[(&str, &str)],
	) -> (String, Sprite) {
		let sprite = Sprite {
			name: Some(name.to_owned()),
			id,
			object_type: kind.map(|k| object_type_index(k).expect("a test object type")),
			flags: flags
				.iter()
				.map(|f| flag_index(f).expect("a test flag"))
				.collect(),
			properties: props
				.iter()
				.map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
				.collect(),
			..Sprite::default()
		};
		(name.to_owned(), sprite)
	}

	fn sprites() -> TileSprites {
		TileSprites::new(
			[
				sprite("floor_a", 1, None, &["solidfloor"], &[]),
				sprite("wall_a", 2, None, &["WallW"], &[]),
				sprite("table_a", 3, None, &[], &[]),
				sprite("stairs_a", 4, Some("stairsTN"), &[], &[]),
				sprite("ramp_a", 5, None, &[], &[("SlopedSurfaceDirection", "N")]),
				sprite("floor_b", 6, None, &["solidfloor"], &[]),
			]
			.into_iter()
			.collect(),
		)
	}

	fn square(x: i32, y: i32, level: i32, mask: i32, tiles: &[i32]) -> StampSquare {
		StampSquare {
			x,
			y,
			level,
			keep_mask: mask,
			tiles: tiles.to_vec(),
		}
	}

	/// One chunk, two levels. Tile table: floor_a, wall_a, table_a, stairs_a, ramp_a, floor_b.
	fn stamp(squares: Vec<StampSquare>) -> Stamp {
		Stamp {
			tiles: [
				"floor_a",
				"wall_a",
				"table_a",
				"stairs_a",
				"ramp_a",
				"floor_b",
				"missing_a",
			]
			.map(String::from)
			.to_vec(),
			width_chunks: 1,
			height_chunks: 1,
			levels: 2,
			rooms: Vec::new(),
			buildings: Vec::new(),
			squares,
		}
	}

	fn placement(x: i32, y: i32, z: i32) -> Placement {
		Placement {
			x,
			y,
			z,
			width: 8,
			height: 8,
			name: "s".into(),
		}
	}

	fn chunk_with(sprites: &mut TileSprites, at: (i32, u8, u8), tiles: &[&str]) -> CreatedChunk {
		let mut chunk = CreatedChunk::default();
		let mut here = SquareObjects::default();
		for name in tiles {
			here.place_tile(sprites, sprites.key(name).unwrap());
		}
		chunk.squares.insert(at, here);
		chunk
	}

	fn names(chunk: &CreatedChunk, sprites: &TileSprites, at: (i32, u8, u8)) -> Vec<String> {
		chunk.squares[&at]
			.objects
			.iter()
			.map(|o| sprites.name(o.visible_sprite()).to_owned())
			.collect()
	}

	fn stamp_it(
		chunk: &mut CreatedChunk,
		sprites: &mut TileSprites,
		stamp: &Stamp,
		at: &Placement,
	) {
		let tiles = StampTiles::new(stamp);
		stamp_chunk(chunk, sprites, (1, 1), std::slice::from_ref(at), &|_| {
			Some(&tiles)
		});
	}

	#[test]
	fn the_keep_mask_decides_which_old_objects_stay_before_the_stamp_tiles_are_placed() {
		let mut sprites = sprites();
		let old = ["floor_a", "wall_a", "table_a"];
		// The placement's corner is square (8, 8) of the world, the chunk (1, 1)'s first square.
		for (mask, kept) in [
			(0, vec![]),
			(1, vec!["floor_a"]),
			(2, vec!["wall_a"]),
			(4, vec!["table_a"]),
			(5, vec!["floor_a", "table_a"]),
			(7, vec!["floor_a", "wall_a", "table_a"]),
		] {
			let mut chunk = chunk_with(&mut sprites, (0, 0, 0), &old);
			let stamp = stamp(vec![square(0, 0, 0, mask, &[5])]);
			stamp_it(&mut chunk, &mut sprites, &stamp, &placement(8, 8, 0));
			let mut expected: Vec<String> = kept.iter().map(|s| (*s).to_owned()).collect();
			expected.push("floor_b".to_owned());
			assert_eq!(names(&chunk, &sprites, (0, 0, 0)), expected, "mask {mask}");
		}
	}

	#[test]
	fn a_square_without_tiles_is_not_touched_and_a_missing_square_is_created() {
		let mut sprites = sprites();
		let mut chunk = chunk_with(&mut sprites, (0, 1, 1), &["table_a"]);
		let stamp = stamp(vec![square(1, 1, 0, 0, &[]), square(2, 2, 1, 0, &[2])]);
		stamp_it(&mut chunk, &mut sprites, &stamp, &placement(8, 8, -3));
		assert_eq!(names(&chunk, &sprites, (0, 1, 1)), ["table_a"]);
		assert_eq!(names(&chunk, &sprites, (-2, 2, 2)), ["table_a"]);
		assert_eq!(chunk.squares.len(), 2);
	}

	#[test]
	fn the_floor_above_the_stamps_top_level_goes_when_stairs_or_a_slope_are_below() {
		for tile in [3, 4] {
			let mut sprites = sprites();
			let mut chunk = chunk_with(&mut sprites, (-1 + 2, 0, 0), &["floor_a", "table_a"]);
			let stamp = stamp(vec![square(0, 0, 1, 0, &[tile])]);
			// Levels -3 and -2; the square at level -1 is above the stamp.
			let mut above = chunk_with(&mut sprites, (-1, 0, 0), &["floor_a", "table_a"]);
			stamp_it(&mut above, &mut sprites, &stamp, &placement(8, 8, -3));
			assert_eq!(
				names(&above, &sprites, (-1, 0, 0)),
				["table_a"],
				"tile {tile}"
			);
			stamp_it(&mut chunk, &mut sprites, &stamp, &placement(8, 8, -3));
			assert_eq!(
				names(&chunk, &sprites, (1, 0, 0)),
				["floor_a", "table_a"],
				"other levels stay"
			);
		}
		let mut sprites = sprites();
		let mut plain = chunk_with(&mut sprites, (-1, 0, 0), &["floor_a"]);
		let stamp = stamp(vec![square(0, 0, 1, 0, &[2])]);
		stamp_it(&mut plain, &mut sprites, &stamp, &placement(8, 8, -3));
		assert_eq!(
			names(&plain, &sprites, (-1, 0, 0)),
			["floor_a"],
			"no stairs, no change"
		);
	}

	#[test]
	fn a_placement_reaches_a_chunk_one_square_beyond_its_stored_size_east_and_south() {
		// Chunk (1, 1) covers squares 8 to 15 both ways; the stored box is 2 by 2.
		let reaches = |x, y| {
			let mut p = placement(x, y, 0);
			(p.width, p.height) = (2, 2);
			reaches_chunk(&p, (1, 1))
		};
		assert!(
			!reaches(5, 8),
			"5 + 2 + 1 = 8 does not pass the chunk's first square"
		);
		assert!(reaches(6, 8));
		assert!(reaches(15, 15));
		assert!(!reaches(16, 8));
		assert!(!reaches(8, 5) && reaches(8, 6));
		assert!(!reaches(i32::MAX, i32::MAX) && !reaches(i32::MIN, i32::MIN));
	}

	#[test]
	fn a_stamp_the_result_owns_writes_the_same_squares_as_a_borrowed_one() {
		let stamp = stamp(vec![square(0, 0, 0, 1, &[5]), square(1, 0, 0, 0, &[2])]);
		let mut borrowed = chunk_with(&mut sprites(), (0, 0, 0), &[]);
		let mut owned = chunk_with(&mut sprites(), (0, 0, 0), &[]);
		let (mut sprites_a, mut sprites_b) = (sprites(), sprites());
		let at = placement(8, 8, 0);
		stamp_it(&mut borrowed, &mut sprites_a, &stamp, &at);
		let tiles = StampTiles::owned(stamp.clone());
		stamp_chunk(
			&mut owned,
			&mut sprites_b,
			(1, 1),
			std::slice::from_ref(&at),
			&|_| Some(&tiles),
		);
		assert_eq!(tiles.stamp(), &stamp);
		for place in [(0, 0, 0), (0, 1, 0)] {
			assert_eq!(
				names(&borrowed, &sprites_a, place),
				names(&owned, &sprites_b, place)
			);
		}
		assert_eq!(names(&owned, &sprites_b, (0, 1, 0)), ["table_a"]);
	}

	#[test]
	fn a_tile_the_table_lacks_is_reported_and_places_nothing() {
		let mut sprites = sprites();
		let mut chunk = CreatedChunk::default();
		let stamp = stamp(vec![square(0, 0, 0, 0, &[6, 2, 99])]);
		stamp_it(&mut chunk, &mut sprites, &stamp, &placement(8, 8, 0));
		assert_eq!(names(&chunk, &sprites, (0, 0, 0)), ["table_a"]);
		assert_eq!(chunk.problems.len(), 2);
	}
}
