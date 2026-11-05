//! A stamp file (`media/binmap/*.pzby`, `media/basement_access/*.pzby`; spec map-extras.md B1, B2, B3).

use crate::maps::MapFileError;
use crate::maps::bytes::ByteReader;
use crate::maps::grid::{CHUNK_SQUARES, SQUARES_PER_CHUNK_LEVEL};
use crate::maps::header::{RoomRecord, read_buildings, read_rooms, read_tile_table};
use crate::maps::rooms::is_empty_outside_name;

/// B1: the magic and the only version read.
const STAMP_MAGIC: &[u8; 4] = b"PZBY";
const STAMP_VERSION: i32 = 0;
/// B1: bytes per chunk table entry (the low 4 bytes hold the offset).
const CHUNK_ENTRY_BYTES: usize = 8;
/// B2: the marker of a run of empty squares and the largest count that means an empty square.
const EMPTY_RUN_MARKER: i32 = -1;
const LARGEST_EMPTY_COUNT: i32 = 1;
/// B2: keep mask bits.
pub const KEEP_FLOORS: i32 = 1;
pub const KEEP_WALLS: i32 = 2;
pub const KEEP_OTHER_OBJECTS: i32 = 4;

/// One square of a stamp that holds tiles or a mask.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StampSquare {
	/// Position from the stamp's corner, in squares.
	pub x: i32,
	pub y: i32,
	/// Level from the stamp's lowest level.
	pub level: i32,
	/// B2: the keep mask; 0 when the square has none.
	pub keep_mask: i32,
	/// B2: indices into the stamp's tile table, in file order.
	pub tiles: Vec<i32>,
}

/// A stamp: tile names, size, rooms (positions from the stamp's corner), buildings and squares.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stamp {
	pub tiles: Vec<String>,
	pub width_chunks: i32,
	pub height_chunks: i32,
	pub levels: i32,
	pub rooms: Vec<RoomRecord>,
	/// Room numbers (0-based) of each building.
	pub buildings: Vec<Vec<i32>>,
	/// Squares with tiles or a mask, by level, x, y.
	pub squares: Vec<StampSquare>,
}

/// The bounds of a stamp's single building from its corner: x, y, width, height.
pub type StampBounds = (i32, i32, i32, i32);

impl Stamp {
	/// B4: the bounds of the building, when the stamp has exactly one building with a rectangle.
	pub fn single_building_bounds(&self) -> Option<StampBounds> {
		let [building] = self.buildings.as_slice() else {
			return None;
		};
		let rects = building
			.iter()
			.filter_map(|&r| self.rooms.get(usize::try_from(r).ok()?))
			.flat_map(|room| room.rects.iter());
		let (mut low, mut high) = ((i32::MAX, i32::MAX), (i32::MIN, i32::MIN));
		let mut any = false;
		for rect in rects {
			any = true;
			low = (low.0.min(rect.x), low.1.min(rect.y));
			high = (high.0.max(rect.x2()), high.1.max(rect.y2()));
		}
		any.then(|| (low.0, low.1, high.0 - low.0, high.1 - low.1))
	}

	/// B6f: the highest level of a room (not an outside area) of the stamp's single building, when it has one.
	pub fn highest_room_level(&self) -> Option<i32> {
		let [building] = self.buildings.as_slice() else {
			return None;
		};
		building
			.iter()
			.filter_map(|&r| self.rooms.get(usize::try_from(r).ok()?))
			.filter(|room| !is_empty_outside_name(&room.name))
			.map(|room| room.level)
			.max()
	}

	/// The lowest level the stamp's rooms use, 0 when it has no room.
	pub fn lowest_room_level(&self) -> i32 {
		self.rooms.iter().map(|r| r.level).min().unwrap_or(0)
	}

	/// The tile name of a tile index, when it is in the table.
	pub fn tile_name(&self, index: i32) -> Option<&str> {
		self.tiles
			.get(usize::try_from(index).ok()?)
			.map(String::as_str)
	}
}

/// B1, B2: reads a stamp file. A file of the older layout (B3), a truncated file or a bad count is an error.
/// Never panics.
pub fn read_stamp(bytes: &[u8]) -> Result<Stamp, MapFileError> {
	let short = |what: &str| MapFileError::new(format!("stamp ends inside {what}"));
	let mut reader = ByteReader::new(bytes);
	if !reader.skip_if(STAMP_MAGIC) {
		return Err(MapFileError::new("not a stamp file (no PZBY)"));
	}
	let version = reader.number().ok_or_else(|| short("the version"))?;
	if version != STAMP_VERSION {
		return Err(MapFileError::new(format!(
			"unsupported stamp version {version}"
		)));
	}
	let tiles = read_tile_table(&mut reader).ok_or_else(|| short("the tile table"))?;
	let (width_chunks, height_chunks, levels) =
		match (reader.number(), reader.number(), reader.number()) {
			(Some(w), Some(h), Some(l)) if w >= 0 && h >= 0 && l >= 0 => (w, h, l),
			(Some(_), Some(_), Some(_)) => return Err(MapFileError::new("negative stamp size")),
			_ => return Err(short("the size")),
		};
	let rooms = read_rooms(&mut reader, (0, 0)).ok_or_else(|| short("the rooms"))?;
	let buildings = read_buildings(&mut reader).ok_or_else(|| short("the buildings"))?;
	let chunk_count = width_chunks
		.checked_mul(height_chunks)
		.and_then(|n| usize::try_from(n).ok())
		.filter(|&n| {
			n.checked_mul(CHUNK_ENTRY_BYTES)
				.is_some_and(|b| b <= reader.remaining())
		})
		.ok_or_else(|| short("the chunk table"))?;
	let table = reader
		.take(chunk_count * CHUNK_ENTRY_BYTES)
		.ok_or_else(|| short("the chunk table"))?;
	let offsets: Vec<usize> = table
		.as_chunks::<CHUNK_ENTRY_BYTES>()
		.0
		.iter()
		.map(entry_offset)
		.collect::<Option<_>>()
		.ok_or_else(|| MapFileError::new("a chunk offset is out of range"))?;
	let mut squares = Vec::new();
	for (index, &offset) in offsets.iter().enumerate() {
		if offset != reader.position() {
			return Err(MapFileError::new(
				"chunk data is not where the chunk table says (an older layout, B3)",
			));
		}
		let (chunk_x, chunk_y) = (index as i32 % width_chunks, index as i32 / width_chunks);
		read_chunk(&mut reader, levels, (chunk_x, chunk_y), &mut squares)?;
	}
	Ok(Stamp {
		tiles,
		width_chunks,
		height_chunks,
		levels,
		rooms,
		buildings,
		squares,
	})
}

/// B1: the low four bytes are the offset; the high four must be 0.
fn entry_offset(entry: &[u8; CHUNK_ENTRY_BYTES]) -> Option<usize> {
	let low = i32::from_le_bytes([entry[0], entry[1], entry[2], entry[3]]);
	let high = u32::from_le_bytes([entry[4], entry[5], entry[6], entry[7]]);
	if high != 0 {
		return None;
	}
	usize::try_from(low).ok()
}

/// One plane of a chunk: the squares with values, as (x, y, level, values).
type Plane = Vec<(i32, i32, i32, Vec<i32>)>;

fn read_chunk(
	reader: &mut ByteReader<'_>,
	levels: i32,
	(chunk_x, chunk_y): (i32, i32),
	out: &mut Vec<StampSquare>,
) -> Result<(), MapFileError> {
	let masks = read_plane(reader, levels)?;
	let tiles = read_plane(reader, levels)?;
	let origin = (chunk_x * CHUNK_SQUARES, chunk_y * CHUNK_SQUARES);
	let mut merged: std::collections::BTreeMap<(i32, i32, i32), StampSquare> =
		std::collections::BTreeMap::new();
	for (x, y, level, values) in masks {
		let square = StampSquare {
			x: origin.0 + x,
			y: origin.1 + y,
			level,
			keep_mask: values.first().copied().unwrap_or(0),
			tiles: Vec::new(),
		};
		merged.insert((level, square.x, square.y), square);
	}
	for (x, y, level, values) in tiles {
		let key = (level, origin.0 + x, origin.1 + y);
		merged
			.entry(key)
			.or_insert_with(|| StampSquare {
				x: key.1,
				y: key.2,
				level,
				keep_mask: 0,
				tiles: Vec::new(),
			})
			.tiles = values;
	}
	out.extend(merged.into_values());
	Ok(())
}

/// B2: a plane of 8 by 8 squares per level (levels from the lowest, x outer, y inner), run-length coded: -1 and a
/// run length for empty squares, a count above 1 followed by count - 1 values.
fn read_plane(reader: &mut ByteReader<'_>, levels: i32) -> Result<Plane, MapFileError> {
	let short = || MapFileError::new("stamp chunk data ends inside a square");
	let mut plane = Vec::new();
	let mut empty_left: i64 = 0;
	for level in 0..levels {
		for x in 0..CHUNK_SQUARES {
			for y in 0..CHUNK_SQUARES {
				if empty_left > 0 {
					empty_left -= 1;
					continue;
				}
				let count = reader.number().ok_or_else(short)?;
				if count == EMPTY_RUN_MARKER {
					let run = reader.number().ok_or_else(short)?;
					empty_left = if run > 0 { i64::from(run) - 1 } else { 0 };
				} else if count > LARGEST_EMPTY_COUNT {
					let wanted = usize::try_from(count - 1).map_err(|_| short())?;
					if wanted > reader.remaining() {
						return Err(short());
					}
					let values: Option<Vec<i32>> = (0..wanted).map(|_| reader.number()).collect();
					plane.push((x, y, level, values.ok_or_else(short)?));
				}
			}
		}
	}
	debug_assert!(plane.len() <= SQUARES_PER_CHUNK_LEVEL * levels.max(0) as usize);
	Ok(plane)
}

#[cfg(test)]
mod tests {
	use super::*;

	fn number(out: &mut Vec<u8>, n: i32) {
		out.extend(n.to_le_bytes());
	}

	fn text(out: &mut Vec<u8>, t: &str) {
		out.extend(t.as_bytes());
		out.push(b'\n');
	}

	/// A stamp of one chunk and one level with one room, one building, a mask square and a tiled square.
	fn sample() -> Vec<u8> {
		let mut out = Vec::new();
		out.extend(STAMP_MAGIC);
		number(&mut out, 0);
		number(&mut out, 2);
		text(&mut out, " floors_a_01 \r");
		text(&mut out, "walls_b_02");
		for n in [1, 1, 1, 1] {
			number(&mut out, n);
		}
		text(&mut out, "kitchen");
		for n in [-1, 1, 2, 3, 4, 2, 0] {
			number(&mut out, n);
		}
		for n in [1, 1, 0] {
			number(&mut out, n);
		}
		let table_at = out.len();
		out.extend([0; 8]);
		let body_at = out.len() as i32;
		out[table_at..table_at + 4].copy_from_slice(&body_at.to_le_bytes());
		// Mask plane: square (0, 0) has mask 3, then 63 empty squares in one run.
		for n in [2, 3, EMPTY_RUN_MARKER, 63] {
			number(&mut out, n);
		}
		// Tile plane: 9 empty squares in a run, then square (1, 1) with tiles 0 and 1, then 54 empty.
		for n in [EMPTY_RUN_MARKER, 9, 3, 0, 1, EMPTY_RUN_MARKER, 54] {
			number(&mut out, n);
		}
		out
	}

	#[test]
	fn a_stamp_gives_trimmed_tiles_rooms_buildings_and_squares() {
		let stamp = read_stamp(&sample()).unwrap();
		assert_eq!(stamp.tiles, ["floors_a_01", "walls_b_02"]);
		assert_eq!(
			(stamp.width_chunks, stamp.height_chunks, stamp.levels),
			(1, 1, 1)
		);
		assert_eq!(stamp.rooms[0].name, "kitchen");
		assert_eq!(stamp.single_building_bounds(), Some((2, 3, 4, 2)));
		assert_eq!(stamp.lowest_room_level(), -1);
		assert_eq!(stamp.squares.len(), 2);
		assert_eq!(
			(
				stamp.squares[0].x,
				stamp.squares[0].keep_mask,
				stamp.squares[0].tiles.len()
			),
			(0, 3, 0)
		);
		assert_eq!(
			(
				stamp.squares[1].x,
				stamp.squares[1].y,
				stamp.squares[1].tiles.clone()
			),
			(1, 1, vec![0, 1])
		);
		assert_eq!(stamp.tile_name(1), Some("walls_b_02"));
		assert_eq!(stamp.tile_name(9), None);
	}

	#[test]
	fn a_stamp_needs_exactly_one_building_for_bounds() {
		let mut stamp = read_stamp(&sample()).unwrap();
		stamp.buildings.push(vec![0]);
		assert_eq!(stamp.single_building_bounds(), None);
		stamp.buildings.clear();
		assert_eq!(stamp.single_building_bounds(), None);
	}

	#[test]
	fn bad_stamps_are_errors_and_never_panics() {
		let good = sample();
		assert!(read_stamp(b"").is_err());
		assert!(read_stamp(b"PZB").is_err());
		let mut wrong_version = good.clone();
		wrong_version[4] = 7;
		assert!(read_stamp(&wrong_version).is_err());
		let mut no_magic = good.clone();
		no_magic[0] = b'X';
		assert!(read_stamp(&no_magic).is_err());
		for cut in 0..good.len() {
			let _ = read_stamp(&good[..cut]);
		}
		let mut huge = good;
		huge[8..12].copy_from_slice(&i32::MAX.to_le_bytes());
		assert!(read_stamp(&huge).is_err());
	}
}
