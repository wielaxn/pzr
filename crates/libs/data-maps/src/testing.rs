//! Invented map files for tests: cell headers, squares files, folders and the two-folder grid of experiment E21. Used by
//! the tests of this crate and, through the `testing` feature, by the tests of `pz-world`, whose rules read a [`MetaGrid`].

use std::collections::BTreeMap;

use super::grid::CHUNKS_PER_CELL;
use super::{MAP_INFO_FILE, MapFolder, MetaGrid};

/// An invented room: name, level, rectangles (cell-relative x, y, w, h), meta objects (type, x, y).
pub struct TestRoom<'a> {
	pub name: &'a str,
	pub level: i32,
	pub rects: Vec<[i32; 4]>,
	pub objects: Vec<[i32; 3]>,
}

pub fn room<'a>(name: &'a str, level: i32, rects: Vec<[i32; 4]>) -> TestRoom<'a> {
	TestRoom {
		name,
		level,
		rects,
		objects: Vec::new(),
	}
}

pub(super) fn number(out: &mut Vec<u8>, n: i32) {
	out.extend(n.to_le_bytes());
}

pub(super) fn text(out: &mut Vec<u8>, t: &str) {
	out.extend(t.as_bytes());
	out.push(b'\n');
}

/// A version 1 header with the magic: tiles, levels, rooms, buildings (room numbers), one intensity for every
/// chunk.
pub fn header_bytes(
	tiles: &[&str],
	levels: (i32, i32),
	rooms: &[TestRoom<'_>],
	buildings: &[Vec<i32>],
	intensity: u8,
) -> Vec<u8> {
	let mut out = b"LOTH".to_vec();
	number(&mut out, 1);
	number(&mut out, tiles.len() as i32);
	tiles.iter().for_each(|t| text(&mut out, t));
	[8, 8, levels.0, levels.1, rooms.len() as i32]
		.iter()
		.for_each(|&n| number(&mut out, n));
	for r in rooms {
		text(&mut out, r.name);
		number(&mut out, r.level);
		number(&mut out, r.rects.len() as i32);
		r.rects.iter().flatten().for_each(|&n| number(&mut out, n));
		number(&mut out, r.objects.len() as i32);
		r.objects
			.iter()
			.flatten()
			.for_each(|&n| number(&mut out, n));
	}
	number(&mut out, buildings.len() as i32);
	for b in buildings {
		number(&mut out, b.len() as i32);
		b.iter().for_each(|&n| number(&mut out, n));
	}
	out.extend(vec![intensity; CHUNKS_PER_CELL]);
	out
}

/// A squares file with the magic where each listed chunk (lx, ly) holds the given square words (P3), and every
/// other chunk is one run of empty squares over `levels` levels.
pub fn squares_bytes(chunks: &[((i32, i32), Vec<i32>)], levels: i32) -> Vec<u8> {
	let mut out = b"LOTP".to_vec();
	number(&mut out, 1);
	number(&mut out, CHUNKS_PER_CELL as i32);
	let table_at = out.len();
	out.resize(table_at + CHUNKS_PER_CELL * 8, 0);
	for index in 0..CHUNKS_PER_CELL {
		let (lx, ly) = ((index / 32) as i32, (index % 32) as i32);
		let offset = out.len() as i32;
		out[table_at + index * 8..table_at + index * 8 + 4].copy_from_slice(&offset.to_le_bytes());
		match chunks.iter().find(|(c, _)| *c == (lx, ly)) {
			Some((_, words)) => words.iter().for_each(|&w| number(&mut out, w)),
			None => [-1, 64 * levels].iter().for_each(|&w| number(&mut out, w)),
		}
	}
	out
}

pub fn folder(name: &str, files: Vec<(String, Vec<u8>)>) -> MapFolder {
	let mut all: BTreeMap<String, Vec<u8>> = files.into_iter().collect();
	all.insert(MAP_INFO_FILE.to_owned(), b"fixed2x=true\n".to_vec());
	MapFolder::from_memory(name, all)
}

/// The low folder's chunk 25,25 of cell 4,28: level 0 squares (0,0) and (0,1) hold floor_b, level 1 square (0,0)
/// too; the rest are empty runs.
const LOW_WORDS: [i32; 13] = [2, -1, 0, 2, -1, 0, -1, 62, 2, -1, 0, -1, 63];

/// Two folders sharing cell (4, 28) and holding the legacy cell (4, 24) through cells (4, 28) and (5, 29), as
/// experiment E21 does: the high folder's rooms come first, the low folder's building under the legacy cell is
/// dropped, and a high-folder building outside its legacy cells is listed twice.
pub fn two_folders() -> MetaGrid {
	let high_rooms = [
		room("kitchen", 0, vec![[200, 200, 4, 4]]),
		room("emptyoutside", 0, vec![[200, 204, 2, 2]]),
		room("shed", 0, vec![[10, 10, 2, 2]]),
	];
	let high = folder(
		"High",
		vec![
			(
				"4_28.lotheader".into(),
				header_bytes(&["floor_a"], (0, 0), &high_rooms, &[vec![0, 1], vec![2]], 3),
			),
			(
				"5_29.lotheader".into(),
				header_bytes(&[], (0, 0), &[], &[], 0),
			),
			(
				"world_4_28.lotpack".into(),
				squares_bytes(&[((25, 25), vec![2, -1, 0, -1, 63])], 1),
			),
		],
	);
	let low_rooms = [
		room("garage", 0, vec![[201, 201, 2, 2]]),
		room("barn", 0, vec![[0, 0, 3, 3]]),
	];
	let low = folder(
		"Low",
		vec![
			(
				"4_28.lotheader".into(),
				header_bytes(&["floor_b"], (0, 1), &low_rooms, &[vec![0], vec![1]], 7),
			),
			(
				"4_29.lotheader".into(),
				header_bytes(&[], (0, 0), &[], &[], 5),
			),
			(
				"world_4_28.lotpack".into(),
				squares_bytes(&[((25, 25), LOW_WORDS.to_vec())], 2),
			),
		],
	);
	MetaGrid::load(vec![high, low])
}
