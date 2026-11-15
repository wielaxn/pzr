//! Tests of the map readers and the meta grid on invented cell files (spec map-files.md).

use super::grid::CHUNKS_PER_CELL;
use super::testing::{TestRoom, header_bytes, number, room, squares_bytes, text, two_folders};
use super::*;

#[test]
fn a_header_gives_trimmed_tiles_absolute_rooms_and_its_intensity() {
	let rooms = [TestRoom {
		name: " kitchen ",
		level: 0,
		rects: vec![[1, 2, 3, 4]],
		objects: vec![[7, 2, 3]],
	}];
	let bytes = header_bytes(&[" floor_1 ", "wall_2"], (-1, 2), &rooms, &[vec![0]], 9);
	let header = read_cell_header(&bytes, (1, 2)).unwrap();
	assert_eq!(
		header.tiles.iter().map(|tile| &**tile).collect::<Vec<_>>(),
		["floor_1", "wall_2"]
	);
	assert_eq!((header.lowest_level, header.highest_level), (-1, 2));
	assert_eq!(header.rooms[0].name, " kitchen ");
	let rect = header.rooms[0].rects[0];
	assert_eq!((rect.x, rect.y, rect.width, rect.height), (257, 514, 3, 4));
	assert_eq!(
		(
			header.rooms[0].meta_objects[0].x,
			header.rooms[0].meta_objects[0].y
		),
		(258, 515)
	);
	assert_eq!(header.buildings, [vec![0]]);
	assert_eq!(
		(header.stored_intensity(0, 0), header.trailing_bytes),
		(9, 0)
	);
}

#[test]
fn a_header_without_magic_takes_its_version_from_the_first_number() {
	let mut bytes = Vec::new();
	number(&mut bytes, 0);
	number(&mut bytes, 1);
	text(&mut bytes, "t_0");
	bytes.push(0);
	[8, 8, 3, 0, 0].iter().for_each(|&n| number(&mut bytes, n));
	bytes.extend([0u8; CHUNKS_PER_CELL]);
	let header = read_cell_header(&bytes, (0, 0)).unwrap();
	assert_eq!(
		(header.version, header.lowest_level, header.highest_level),
		(0, 0, 2)
	);
}

#[test]
fn bad_versions_and_chunk_sizes_make_a_header_unreadable() {
	let mut bytes = header_bytes(&[], (0, 0), &[], &[], 0);
	bytes[4] = 2;
	assert!(read_cell_header(&bytes, (0, 0)).is_err());
	let mut bytes = header_bytes(&[], (0, 0), &[], &[], 0);
	bytes[12] = 10;
	assert!(read_cell_header(&bytes, (0, 0)).is_err());
}

#[test]
fn truncated_or_garbage_files_are_errors_not_panics() {
	let header = header_bytes(
		&["a"],
		(0, 1),
		&[room("r", 0, vec![[0, 0, 1, 1]])],
		&[vec![0]],
		1,
	);
	for end in 0..header.len() {
		assert!(
			read_cell_header(&header[..end], (0, 0)).is_err(),
			"prefix {end}"
		);
	}
	let squares = squares_bytes(&[((0, 0), vec![3, -1, 0, 0, -1, 200])], 1);
	for end in 0..squares.len().min(CHUNK_TABLE_LEN + 40) {
		let _ = read_chunk_table(&squares[..end]);
		let _ = read_chunk_squares(&squares[end..], 0..=1);
	}
	let garbage: Vec<u8> = (0..5000u32)
		.map(|i| (i.wrapping_mul(2_654_435_761) >> 13) as u8)
		.collect();
	let _ = read_cell_header(&garbage, (0, 0));
	let _ = read_chunk_squares(&garbage, -32..=31);
	let _ = read_collision_summary(&garbage);
}

const CHUNK_TABLE_LEN: usize = squares::CHUNK_TABLE_BYTES;

#[test]
fn square_lists_run_length_encode_empty_squares_across_levels() {
	// Level 0: square (0,0) holds tiles 0 and 1, then a run of 63 empty squares crosses into level 1 for 1 more;
	// (0,1) of level 1 is empty (count 1), (0,2) is a run of length 0 (one empty square), (0,3) holds tile 1 (room -1).
	let mut words: Vec<i32> = vec![3, 5, 0, 1, -1, 64, 1, -1, 0, 2, -1, 1];
	words.extend([-1, 60]);
	let chunk = read_chunk_squares(
		&words
			.iter()
			.flat_map(|w| w.to_le_bytes())
			.collect::<Vec<_>>(),
		0..=1,
	)
	.unwrap();
	let squares: Vec<(u8, u8, i32)> = chunk.squares.iter().map(|s| (s.x, s.y, s.z)).collect();
	assert_eq!(squares, [(0, 0, 0), (0, 3, 1)]);
	assert_eq!(chunk.tiles_of(&chunk.squares[0]), [0, 1]);
	assert_eq!(chunk.squares[0].stored_room, 5);
	assert_eq!(chunk.tiles_of(&chunk.squares[1]), [1]);
}

#[test]
fn the_chunk_table_is_chunk_x_major_and_squares_files_without_magic_start_earlier() {
	let bytes = squares_bytes(&[((1, 0), vec![2, -1, 4, -1, 63])], 1);
	let table = read_chunk_table(&bytes).unwrap();
	let start = table.chunk_start(1, 0).unwrap();
	let chunk = read_chunk_squares(&bytes[start..], 0..=0).unwrap();
	assert_eq!(chunk.tiles, [4]);
	let mut old = bytes[8..].to_vec();
	let shift = 8u32;
	for i in 0..CHUNKS_PER_CELL {
		let at = 4 + i * 8;
		let offset = u32::from_le_bytes([old[at], old[at + 1], old[at + 2], old[at + 3]]) - shift;
		old[at..at + 4].copy_from_slice(&offset.to_le_bytes());
	}
	let table = read_chunk_table(&old).unwrap();
	assert_eq!(
		(table.version, table.chunk_start(1, 0)),
		(0, Some(start - 8))
	);
}

#[test]
fn rooms_of_a_shared_cell_append_and_buildings_under_a_higher_legacy_cell_drop() {
	let grid = two_folders();
	let cell = &grid.cells[&(4, 28)];
	assert_eq!(cell.room_count, 5);
	let ids: Vec<i64> = grid
		.rooms
		.iter()
		.filter(|r| r.cell == (4, 28))
		.map(|r| r.id)
		.collect();
	let first = cell_based_id((4, 28), 0);
	assert_eq!(ids, (0..5).map(|n| first + n).collect::<Vec<_>>());
	let kept: Vec<i64> = cell
		.buildings
		.iter()
		.map(|&b| grid.buildings[b].id)
		.collect();
	// The low folder's garage (corner 1225,7369: legacy cell 4,24) drops; its barn (1024,7168: legacy 3,23) stays.
	assert_eq!(kept, [first, first + 1, first + 1]);
	let listed: Vec<(i64, usize)> = grid.listed_buildings().map(|b| (b.id, b.folder)).collect();
	assert_eq!(
		listed,
		[
			(first, 0),
			(first + 1, 0),
			(first + 1, 1),
			(first + 1, 0),
			(first + 1, 1)
		]
	);
	assert_eq!(grid.cells[&(4, 29)].buildings.len(), 0);
}

#[test]
fn a_square_finds_the_last_room_of_its_chunk_that_holds_it_on_its_level() {
	let grid = two_folders();
	let (x, y) = (4 * 256 + 201, 28 * 256 + 201);
	assert_eq!(
		grid.room_at(x, y, 0).map(|r| r.name.as_str()),
		Some("kitchen")
	);
	assert_eq!(grid.room_at(x, y, 1), None);
	assert_eq!(
		grid.room_at(x, y + 4, 0),
		None,
		"outside areas are not rooms"
	);
	assert_eq!(
		grid.empty_outside_at(x, y + 4, 0).map(|r| r.name.as_str()),
		Some("emptyoutside")
	);
	assert_eq!(
		grid.room_at(4 * 256 + 1, 28 * 256 + 1, 0)
			.map(|r| r.name.as_str()),
		Some("barn")
	);
	assert_eq!(
		grid.room_at(4 * 256 + 204, 28 * 256 + 200, 0),
		None,
		"rectangles are half open"
	);
}

#[test]
fn intensity_comes_from_the_first_folder_holding_the_chunk_corner_legacy_cell() {
	let grid = two_folders();
	// Chunk 22,4 of cell 4,28 has its corner 1200,7200 in legacy cell 4,24, which only the high folder has.
	assert_eq!(chunk_intensity(&grid, (4, 28), (22, 4)), 3);
	// Chunk 0,0's corner 1024,7168 is in legacy cell 3,23, which no folder has.
	assert_eq!(chunk_intensity(&grid, (4, 28), (0, 0)), 0);
	// Cell 4,29 is only in the low folder, which has no legacy cell.
	assert_eq!(chunk_intensity(&grid, (4, 29), (22, 0)), 0);
	let reversed = MetaGrid::load(grid.folders.iter().rev().cloned().collect());
	assert_eq!(
		chunk_intensity(&reversed, (4, 28), (22, 4)),
		3,
		"a lower folder with the legacy cell gives it"
	);
}

#[test]
fn a_map_setting_finds_folders_in_the_given_roots_and_keeps_missing_ones_empty() {
	let root = std::env::temp_dir().join(format!("pzr-maps-test-{}", std::process::id()));
	let town = root.join("Town");
	std::fs::create_dir_all(&town).unwrap();
	std::fs::write(town.join(MAP_INFO_FILE), "lots=Base\n").unwrap();
	std::fs::write(
		town.join("1_2.lotheader"),
		header_bytes(&[], (0, 0), &[], &[], 0),
	)
	.unwrap();
	std::fs::write(town.join("world_1_2.lotpack.bak"), b"x").unwrap();
	let found = open_map_folders("Town", std::slice::from_ref(&root)).unwrap();
	assert_eq!(found.lot_directories, ["Town"]);
	assert_eq!(found.folders[0].cells, [(1, 2)]);
	let listed = open_map_folders("Nowhere;Town", std::slice::from_ref(&root)).unwrap();
	assert_eq!(listed.lot_directories, ["Nowhere", "Town"]);
	assert!(listed.folders[0].cells.is_empty());
	std::fs::remove_dir_all(&root).unwrap();
}
