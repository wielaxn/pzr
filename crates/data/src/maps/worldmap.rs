//! The in-game map's vector file `worldmap.xml.bin` (spec map-extras.md V2, V3).
//!
//! Little-endian: magic `IGMB`, version 2, the cell size (256), the grid size in cells, a string table (a 32-bit
//! count, then per text a 16-bit length and UTF-8 bytes), then one slot per grid cell (rows of y outer): -1 for no
//! cell, else the cell's x, y, a feature count and the features. A feature is the geometry type (16-bit string
//! number), a ring count (8 bits), per ring a 16-bit point count and that many 16-bit x, y pairs relative to the
//! cell's corner (not clipped to the cell), a property count (8 bits) and per property two 16-bit string numbers.
//! The dedicated server never reads this file (V1); the client does.

use super::MapFileError;
use super::bytes::ByteReader;

const MAGIC: &[u8; 4] = b"IGMB";
const VERSION: i32 = 2;
const NO_CELL: i32 = -1;

/// A feature of a cell: a geometry type, its rings of points and its properties.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorldMapFeature {
	/// `Polygon`, `LineString`, `Point` in the stock files.
	pub geometry_type: String,
	/// Points relative to the cell's corner.
	pub rings: Vec<Vec<(i16, i16)>>,
	pub properties: Vec<(String, String)>,
}

/// A cell of the file with its features.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorldMapCell {
	pub x: i32,
	pub y: i32,
	pub features: Vec<WorldMapFeature>,
}

/// A whole world map file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorldMap {
	pub cell_squares: i32,
	pub width_cells: i32,
	pub height_cells: i32,
	pub strings: Vec<String>,
	pub cells: Vec<WorldMapCell>,
	pub trailing_bytes: usize,
}

fn i16_of(reader: &mut ByteReader<'_>) -> Option<i16> {
	reader.take(2).map(|b| i16::from_le_bytes([b[0], b[1]]))
}

fn u8_of(reader: &mut ByteReader<'_>) -> Option<u8> {
	reader.take(1).map(|b| b[0])
}

/// V2: reads a world map file. A wrong magic or version, a truncated file or a string number outside the table
/// is an error. Never panics.
pub fn read_world_map(bytes: &[u8]) -> Result<WorldMap, MapFileError> {
	let short = |what: &str| MapFileError::new(format!("world map ends inside {what}"));
	let mut reader = ByteReader::new(bytes);
	if !reader.skip_if(MAGIC) {
		return Err(MapFileError::new("not a world map file (no IGMB)"));
	}
	if reader.number() != Some(VERSION) {
		return Err(MapFileError::new("unsupported world map version"));
	}
	let cell_squares = reader.number().ok_or_else(|| short("the header"))?;
	let (width_cells, height_cells) = match (reader.number(), reader.number()) {
		(Some(w), Some(h)) if w >= 0 && h >= 0 => (w, h),
		_ => return Err(short("the grid size")),
	};
	let string_count = reader.count().ok_or_else(|| short("the string count"))?;
	let mut strings = Vec::with_capacity(string_count);
	for _ in 0..string_count {
		let length = i16_of(&mut reader)
			.and_then(|l| usize::try_from(l).ok())
			.ok_or_else(|| short("a string"))?;
		let text = reader.take(length).ok_or_else(|| short("a string"))?;
		strings.push(String::from_utf8_lossy(text).into_owned());
	}
	let slots = i64::from(width_cells) * i64::from(height_cells);
	let mut cells = Vec::new();
	for _ in 0..slots {
		let x = reader.number().ok_or_else(|| short("a cell slot"))?;
		if x == NO_CELL {
			continue;
		}
		let y = reader.number().ok_or_else(|| short("a cell"))?;
		let feature_count = reader.count().ok_or_else(|| short("a cell"))?;
		let mut features = Vec::with_capacity(feature_count);
		for _ in 0..feature_count {
			features.push(read_feature(&mut reader, &strings)?);
		}
		cells.push(WorldMapCell { x, y, features });
	}
	Ok(WorldMap {
		cell_squares,
		width_cells,
		height_cells,
		strings,
		cells,
		trailing_bytes: reader.remaining(),
	})
}

fn string_of(strings: &[String], number: i16) -> Result<&str, MapFileError> {
	usize::try_from(number)
		.ok()
		.and_then(|n| strings.get(n))
		.map(String::as_str)
		.ok_or_else(|| MapFileError::new("a string number is outside the string table"))
}

fn read_feature(
	reader: &mut ByteReader<'_>,
	strings: &[String],
) -> Result<WorldMapFeature, MapFileError> {
	let short = || MapFileError::new("world map ends inside a feature");
	let geometry_type = string_of(strings, i16_of(reader).ok_or_else(short)?)?.to_owned();
	let ring_count = u8_of(reader).ok_or_else(short)?;
	let mut rings = Vec::with_capacity(usize::from(ring_count));
	for _ in 0..ring_count {
		let points = i16_of(reader)
			.and_then(|n| usize::try_from(n).ok())
			.ok_or_else(short)?;
		if points.saturating_mul(4) > reader.remaining() {
			return Err(short());
		}
		let ring: Option<Vec<(i16, i16)>> = (0..points)
			.map(|_| Some((i16_of(reader)?, i16_of(reader)?)))
			.collect();
		rings.push(ring.ok_or_else(short)?);
	}
	let property_count = u8_of(reader).ok_or_else(short)?;
	let mut properties = Vec::with_capacity(usize::from(property_count));
	for _ in 0..property_count {
		let key = string_of(strings, i16_of(reader).ok_or_else(short)?)?.to_owned();
		let value = string_of(strings, i16_of(reader).ok_or_else(short)?)?.to_owned();
		properties.push((key, value));
	}
	Ok(WorldMapFeature {
		geometry_type,
		rings,
		properties,
	})
}

#[cfg(test)]
mod tests {
	use super::*;

	fn sample() -> Vec<u8> {
		let mut out = Vec::new();
		out.extend(MAGIC);
		for n in [2, 256, 2, 1, 3] {
			out.extend(i32::to_le_bytes(n));
		}
		for text in ["Polygon", "building", "yes"] {
			out.extend((text.len() as i16).to_le_bytes());
			out.extend(text.as_bytes());
		}
		// Slot 1: cell (4, 7) with one polygon of one ring of three points and one property.
		for n in [4, 7, 1] {
			out.extend(i32::to_le_bytes(n));
		}
		out.extend(0i16.to_le_bytes());
		out.push(1);
		out.extend(3i16.to_le_bytes());
		for v in [0i16, 0, 10, -5, 300, 12] {
			out.extend(v.to_le_bytes());
		}
		out.push(1);
		out.extend(1i16.to_le_bytes());
		out.extend(2i16.to_le_bytes());
		// Slot 2: no cell.
		out.extend(i32::to_le_bytes(-1));
		out
	}

	#[test]
	fn a_file_gives_cells_with_features_rings_and_properties() {
		let map = read_world_map(&sample()).unwrap();
		assert_eq!(
			(map.cell_squares, map.width_cells, map.height_cells),
			(256, 2, 1)
		);
		assert_eq!(map.cells.len(), 1);
		let feature = &map.cells[0].features[0];
		assert_eq!((map.cells[0].x, map.cells[0].y), (4, 7));
		assert_eq!(feature.geometry_type, "Polygon");
		assert_eq!(feature.rings, vec![vec![(0, 0), (10, -5), (300, 12)]]);
		assert_eq!(
			feature.properties,
			vec![("building".to_owned(), "yes".to_owned())]
		);
		assert_eq!(map.trailing_bytes, 0);
	}

	#[test]
	fn damaged_files_are_errors_and_never_panics() {
		let good = sample();
		for cut in 0..good.len() {
			assert!(read_world_map(&good[..cut]).is_err(), "cut at {cut}");
		}
		let mut bad_version = good.clone();
		bad_version[4] = 3;
		assert!(read_world_map(&bad_version).is_err());
		let mut bad_string = good.clone();
		bad_string[60] = 9; // the feature's geometry type number: 24 header bytes, 24 string bytes, 12 cell bytes

		assert!(read_world_map(&bad_string).is_err());
		let mut huge_grid = good;
		huge_grid[12..16].copy_from_slice(&i32::MAX.to_le_bytes());
		assert!(read_world_map(&huge_grid).is_err());
		assert!(read_world_map(b"IGMB").is_err());
	}
}
