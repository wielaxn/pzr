//! Tests of the building merge on invented cell files (spec map-extras.md B7).

use super::*;
use pz_data_maps::header::RoomRecord;
use pz_data_maps::testing::{folder, header_bytes, room};

/// Cell (0,0): a house at x 20..26, y 20..26 and a shed at x 28..32; cell (1,0): a hall at x 256..260, y 2..6.
fn grid() -> MetaGrid {
	let first = [
		room("house", 0, vec![[20, 20, 6, 6]]),
		room("shed", 0, vec![[28, 20, 4, 4]]),
	];
	let second = [room("hall", 0, vec![[0, 2, 4, 4]])];
	let files = vec![
		(
			"0_0.lotheader".to_owned(),
			header_bytes(&[], (0, 0), &first, &[vec![0], vec![1]], 0),
		),
		(
			"1_0.lotheader".to_owned(),
			header_bytes(&[], (0, 0), &second, &[vec![0]], 0),
		),
	];
	MetaGrid::load(vec![folder("Test", files)])
}

/// A stamp of one building holding one room per entry: name, level, rectangle from the corner.
fn stamp(rooms: &[(&str, i32, [i32; 4])]) -> Stamp {
	Stamp {
		tiles: Vec::new(),
		width_chunks: 1,
		height_chunks: 1,
		levels: 1,
		rooms: rooms
			.iter()
			.map(|(name, level, r)| RoomRecord {
				name: (*name).to_owned(),
				level: *level,
				rects: vec![SquareRect {
					x: r[0],
					y: r[1],
					width: r[2],
					height: r[3],
				}],
				meta_objects: Vec::new(),
			})
			.collect(),
		buildings: vec![(0..rooms.len() as i32).collect()],
		squares: Vec::new(),
	}
}

fn placement(name: &str, x: i32, y: i32, z: i32) -> Placement {
	Placement {
		x,
		y,
		z,
		width: 2,
		height: 2,
		name: name.to_owned(),
	}
}

fn run(grid: &mut MetaGrid, stamps: &[(&str, Stamp)], placements: &[Placement]) -> PlacedBuildings {
	let find = |p: &Placement| stamps.iter().find(|(n, _)| *n == p.name).map(|(_, s)| s);
	place_buildings(grid, placements, &find)
}

#[test]
fn a_basement_is_the_next_building_and_its_rooms_the_next_rooms_of_its_corner_cell() {
	let mut grid = grid();
	let stamps = [(
		"cellar",
		stamp(&[("cellar", 0, [0, 0, 3, 3]), ("yard", 0, [3, 0, 1, 1])]),
	)];
	let made = run(&mut grid, &stamps, &[placement("cellar", 22, 22, -1)]);
	assert_eq!((made.added, made.merged, made.created.len()), (1, 0, 1));
	let building = grid.listed_buildings().last().unwrap();
	assert!(building.basement);
	assert_eq!(
		building.id,
		cell_based_id((0, 0), 2),
		"after the cell's two buildings"
	);
	let cellar = &grid.rooms[building.rooms[0]];
	assert_eq!((cellar.id, cellar.level), (cell_based_id((0, 0), 2), -1));
	assert_eq!(grid.cells[&(0, 0)].room_count, 4);
	assert_eq!(
		grid.room_at(23, 23, -1).map(|r| r.name.as_str()),
		Some("cellar")
	);
	assert_eq!(
		grid.room_at(23, 23, 0).map(|r| r.name.as_str()),
		Some("house")
	);
	let saved_names: Vec<_> = made.created[0]
		.rooms
		.iter()
		.map(|r| r.name.as_str())
		.collect();
	assert_eq!(saved_names, ["cellar", "yard"]);
}

#[test]
fn an_access_stamp_touching_one_building_joins_it_and_keeps_its_place() {
	let mut grid = grid();
	let before = grid.building_list.len();
	let stamps = [("porch", stamp(&[("porch", 0, [0, 0, 2, 2])]))];
	let made = run(&mut grid, &stamps, &[placement("porch", 22, 26, 0)]);
	assert_eq!((made.added, made.merged), (0, 1));
	assert_eq!(grid.building_list.len(), before);
	let house = &grid.buildings[grid.cells[&(0, 0)].buildings[0]];
	assert_eq!(house.rooms.len(), 2);
	assert_eq!(house.bounds.y2, 28);
	assert_eq!(grid.rooms[house.rooms[1]].id, cell_based_id((0, 0), 2));
	assert_eq!(
		grid.room_at(22, 27, 0).map(|r| r.name.as_str()),
		Some("porch")
	);
}

#[test]
fn an_access_stamp_touching_two_buildings_or_none_is_added_like_a_basement() {
	let mut grid = grid();
	let stamps = [("bridge", stamp(&[("bridge", 0, [0, 0, 2, 2])]))];
	let made = run(
		&mut grid,
		&stamps,
		&[
			placement("bridge", 26, 21, 0),
			placement("bridge", 100, 100, 0),
		],
	);
	assert_eq!((made.added, made.merged), (2, 0));
}

#[test]
fn a_building_in_the_next_cell_moves_to_the_lower_cell_and_both_cells_are_renumbered() {
	let mut grid = grid();
	let stamps = [("link", stamp(&[("link", 0, [0, 0, 3, 2])]))];
	let made = run(&mut grid, &stamps, &[placement("link", 253, 3, 0)]);
	assert_eq!(
		(
			made.merged,
			made.merged_across_cells,
			made.moved_to_lower_cell
		),
		(1, 1, 1)
	);
	assert_eq!(grid.cells[&(1, 0)].buildings.len(), 0);
	assert_eq!(grid.cells[&(1, 0)].room_count, 0);
	assert_eq!(grid.cells[&(0, 0)].buildings.len(), 3);
	assert_eq!(grid.cells[&(0, 0)].room_count, 4);
	let hall = &grid.buildings[*grid.cells[&(0, 0)].buildings.last().unwrap()];
	assert_eq!(hall.id, cell_based_id((0, 0), 2));
	assert_eq!(grid.rooms[hall.rooms[0]].id, cell_based_id((0, 0), 2));
	assert_eq!(grid.rooms[hall.rooms[1]].id, cell_based_id((0, 0), 3));
	assert_eq!(hall.bounds.x, 253);
}

#[test]
fn placements_that_cannot_make_a_building_are_skipped_without_a_panic() {
	let mut grid = grid();
	let before = (grid.buildings.len(), grid.rooms.len());
	let mut no_building = stamp(&[("a", 0, [0, 0, 1, 1])]);
	no_building.buildings.clear();
	let mut no_rects = stamp(&[("b", 0, [0, 0, 1, 1])]);
	no_rects.rooms[0].rects.clear();
	let huge = stamp(&[("c", 0, [0, 0, i32::MAX, i32::MAX])]);
	let fine = stamp(&[("d", 0, [0, 0, 1, 1])]);
	let stamps = [
		("a", no_building),
		("b", no_rects),
		("c", huge),
		("d", fine),
	];
	let placements = [
		placement("a", 22, 22, -1),
		placement("b", 22, 22, -1),
		placement("c", 22, 22, -1),
		placement("missing", 22, 22, -1),
		placement("d", 9000, 9000, -1),
		placement("d", i32::MAX, i32::MIN, i32::MAX),
	];
	let made = run(&mut grid, &stamps, &placements);
	assert!(made.created.is_empty());
	assert_eq!((grid.buildings.len(), grid.rooms.len()), before);
}
