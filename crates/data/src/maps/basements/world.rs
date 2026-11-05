//! Placed stamps become buildings of the meta grid (spec map-extras.md B7).
//!
//! After the placements are known (drawn by B6 or read from a saved file, B9), each placement whose stamp holds a
//! building makes a building of rooms moved to the placement's corner. A building with a room below level 0 (a
//! basement) is added to its corner cell. Any other (an access stamp) joins the one existing building it
//! touches, or is added like a basement when it touches none or several. Ids follow the cell lists, so adding
//! and merging renumber the rooms and buildings of the cells they touch.

use std::collections::{BTreeMap, HashMap, HashSet};

use super::placement::Placement;
use super::save::{SavedBuilding, SavedRoom};
use super::stamp::Stamp;
use crate::maps::grid::{CellPos, cell_of_square};
use crate::maps::header::SquareRect;
use crate::maps::meta::MetaGrid;
use crate::maps::rooms::{Bounds, Building, Room, cell_based_id, is_empty_outside_name};

/// B7b: how far beyond the stamp building's box a room may be to count as a candidate (squares).
const CANDIDATE_REACH: i32 = 1;
/// A stamp whose rooms spread over more squares than this is not placed (guards the chunk loops; stock stamps
/// are at most 50 across).
const LARGEST_STAMP_SPAN: i64 = 10_000;
/// R3: the levels a building without rooms reports.
const NO_ROOMS_MIN_LEVEL: i32 = 100;
const NO_ROOMS_MAX_LEVEL: i32 = -100;

/// What B7 did, for reports and for comparing with the saved file.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PlacedBuildings {
	/// B9: the buildings the placements made before any merge, rooms only (outside areas are not saved, quirk Q066).
	pub created: Vec<SavedBuilding>,
	/// Buildings added to the grid (basements and unmatched access stamps).
	pub added: usize,
	/// Access stamps merged into an existing building.
	pub merged: usize,
	/// Merges across two cells, and those that moved the existing building to the lower cell.
	pub merged_across_cells: usize,
	pub moved_to_lower_cell: usize,
	/// Buildings whose merge found no target cell (lost) or whose corner lies in no cell (left unlisted).
	pub lost: usize,
	pub outside_the_map: usize,
}

/// A building made from a stamp, not yet in the grid: rooms first, outside areas after.
struct PendingBuilding {
	rooms: Vec<Room>,
	outside_areas: Vec<Room>,
	bounds: Bounds,
}

impl PendingBuilding {
	fn min_level(&self) -> i32 {
		self.rooms
			.iter()
			.map(|r| r.level)
			.min()
			.unwrap_or(NO_ROOMS_MIN_LEVEL)
	}

	fn corner_cell(&self) -> CellPos {
		corner_cell(self.bounds)
	}
}

fn corner_cell(bounds: Bounds) -> CellPos {
	(cell_of_square(bounds.x), cell_of_square(bounds.y))
}

/// B7: the building a placement makes: a room for each room record of the stamp (level plus the placement's
/// level, rectangles moved to the placement's corner). A stamp with no building or no rectangle makes none.
fn pending_building(stamp: &Stamp, placement: &Placement) -> Option<PendingBuilding> {
	if stamp.buildings.is_empty() {
		return None;
	}
	let mut pending = PendingBuilding {
		rooms: Vec::new(),
		outside_areas: Vec::new(),
		bounds: Bounds::NOTHING,
	};
	for record in &stamp.rooms {
		let rects: Vec<SquareRect> = record
			.rects
			.iter()
			.map(|r| SquareRect {
				x: r.x.saturating_add(placement.x),
				y: r.y.saturating_add(placement.y),
				width: r.width,
				height: r.height,
			})
			.collect();
		let bounds = Bounds::of_rects(&rects);
		pending.bounds = rects.iter().fold(pending.bounds, Bounds::including);
		let empty_outside = is_empty_outside_name(&record.name);
		// The small id a room is made with: the number of rooms made so far (an outside area keeps it).
		let made_id = pending.rooms.len() as i64;
		let room = Room {
			id: made_id,
			cell: (0, 0),
			name: record.name.clone(),
			level: record.level.saturating_add(placement.z),
			area: rects.iter().map(SquareRect::area).sum(),
			rects,
			meta_objects: Vec::new(),
			bounds,
			empty_outside,
		};
		if empty_outside {
			pending.outside_areas.push(room);
		} else {
			pending.rooms.push(room);
		}
	}
	let spans = |low: i32, high: i32| i64::from(high) - i64::from(low);
	let usable = pending.bounds.x <= pending.bounds.x2
		&& pending.bounds.y <= pending.bounds.y2
		&& spans(pending.bounds.x, pending.bounds.x2) <= LARGEST_STAMP_SPAN
		&& spans(pending.bounds.y, pending.bounds.y2) <= LARGEST_STAMP_SPAN;
	usable.then_some(pending)
}

/// B9: the building as the placement file saves it.
fn saved_building(pending: &PendingBuilding) -> SavedBuilding {
	let to_u16 = |n: i32| n.clamp(0, i32::from(u16::MAX)) as u16;
	SavedBuilding {
		rooms: pending
			.rooms
			.iter()
			.map(|room| SavedRoom {
				name: room.name.clone(),
				level: room.level.clamp(i32::from(i8::MIN), i32::from(i8::MAX)) as i8,
				rects: room
					.rects
					.iter()
					.map(|r| (to_u16(r.x), to_u16(r.y), to_u16(r.width), to_u16(r.height)))
					.collect(),
			})
			.collect(),
	}
}

/// The room lists of the cells (indices into the grid's rooms, in list order): a room's id is its cell and its
/// position here.
struct CellRoomLists {
	lists: BTreeMap<CellPos, Vec<usize>>,
}

impl CellRoomLists {
	fn of(grid: &MetaGrid) -> CellRoomLists {
		let mut lists: BTreeMap<CellPos, Vec<usize>> = BTreeMap::new();
		for (index, room) in grid.rooms.iter().enumerate() {
			lists.entry(room.cell).or_default().push(index);
		}
		CellRoomLists { lists }
	}

	fn len(&self, cell: CellPos) -> usize {
		self.lists.get(&cell).map_or(0, Vec::len)
	}

	fn push(&mut self, cell: CellPos, room: usize) {
		self.lists.entry(cell).or_default().push(room);
	}

	/// B7c: renumbers the cell's rooms and buildings by position.
	fn renumber(&self, grid: &mut MetaGrid, cell: CellPos) {
		for (position, &room) in self.lists.get(&cell).into_iter().flatten().enumerate() {
			grid.rooms[room].id = cell_based_id(cell, position);
			grid.rooms[room].cell = cell;
		}
		let buildings = grid
			.cells
			.get(&cell)
			.map_or_else(Vec::new, |c| c.buildings.clone());
		for (position, building) in buildings.into_iter().enumerate() {
			grid.buildings[building].id = cell_based_id(cell, position);
			grid.buildings[building].cell = cell;
		}
	}
}

/// B7: the buildings the placements make, added to or merged into the grid. `stamp_named` gives a stamp by the
/// name of a placement. Returns what was done; the grid's cells, rooms, buildings, building list and chunk room
/// lists are changed.
pub fn place_buildings<'a>(
	grid: &mut MetaGrid,
	placements: &[Placement],
	stamp_named: &dyn Fn(&Placement) -> Option<&'a Stamp>,
) -> PlacedBuildings {
	let mut result = PlacedBuildings::default();
	let mut pending = Vec::new();
	for placement in placements {
		let origin_cell = (cell_of_square(placement.x), cell_of_square(placement.y));
		let Some(building) = stamp_named(placement)
			.and_then(|stamp| pending_building(stamp, placement))
			.filter(|_| grid.cells.contains_key(&origin_cell))
		else {
			continue;
		};
		result.created.push(saved_building(&building));
		pending.push(building);
	}
	let (lists, base) = (CellRoomLists::of(grid), base_buildings(grid));
	let mut run = Run {
		grid,
		lists,
		base,
		added: Vec::new(),
		merged: Vec::new(),
	};
	for building in pending {
		run.place(building, &mut result);
	}
	run.finish();
	result
}

/// The listed buildings once each, with the number of rooms each has before any stamp joins (B7b: the search for
/// candidates does not see rooms merged from earlier stamps).
fn base_buildings(grid: &MetaGrid) -> Vec<(usize, usize)> {
	let mut seen = HashSet::new();
	grid.building_list
		.iter()
		.copied()
		.filter(|&b| seen.insert(b))
		.map(|b| (b, grid.buildings[b].rooms.len()))
		.collect()
}

/// The merged rooms of one existing building, in the order they joined.
struct MergedRooms {
	target: usize,
	rooms: Vec<usize>,
	outside_areas: Vec<usize>,
}

struct Run<'g> {
	grid: &'g mut MetaGrid,
	lists: CellRoomLists,
	base: Vec<(usize, usize)>,
	/// Buildings added to the grid, in order (their rooms and outside areas enter chunk lists at the end).
	added: Vec<usize>,
	merged: Vec<MergedRooms>,
}

impl Run<'_> {
	fn place(&mut self, building: PendingBuilding, result: &mut PlacedBuildings) {
		let corner = building.corner_cell();
		if !self.grid.cells.contains_key(&corner) {
			result.outside_the_map += 1;
			self.add_unlisted(building);
			return;
		}
		match self.merge_target(&building) {
			Some(target) => self.merge(building, target, result),
			None => {
				self.add(building, corner);
				result.added += 1;
			}
		}
	}

	/// B7a: the building becomes the next building of its corner cell; its rooms (not its outside areas) become
	/// the next rooms of the cell's room list, and it ends the grid's building list.
	fn add(&mut self, building: PendingBuilding, cell: CellPos) {
		let index = self.push_building(building, cell);
		let number = self.grid.cells[&cell].buildings.len();
		self.grid.buildings[index].id = cell_based_id(cell, number);
		let rooms = self.grid.buildings[index].rooms.clone();
		for room in rooms {
			self.grid.rooms[room].id = cell_based_id(cell, self.lists.len(cell));
			self.lists.push(cell, room);
		}
		if let Some(meta) = self.grid.cells.get_mut(&cell) {
			meta.buildings.push(index);
		}
		self.grid.building_list.push(index);
		self.added.push(index);
	}

	/// A building whose corner lies in no cell is listed with the small ids its rooms were made with.
	fn add_unlisted(&mut self, building: PendingBuilding) {
		let cell = building.corner_cell();
		let index = self.push_building(building, cell);
		self.grid.buildings[index].id = index as i64;
		self.grid.building_list.push(index);
	}

	/// Puts the building and its rooms into the grid's tables and returns the building's index.
	fn push_building(&mut self, building: PendingBuilding, cell: CellPos) -> usize {
		let mut rooms = Vec::new();
		let mut outside_areas = Vec::new();
		for (room, is_outside) in building
			.rooms
			.into_iter()
			.map(|r| (r, false))
			.chain(building.outside_areas.into_iter().map(|r| (r, true)))
		{
			let mut room = room;
			room.cell = cell;
			self.grid.rooms.push(room);
			let index = self.grid.rooms.len() - 1;
			if is_outside {
				outside_areas.push(index);
			} else {
				rooms.push(index);
			}
		}
		self.grid.buildings.push(Building {
			id: 0,
			cell,
			folder: 0,
			rooms,
			empty_outside: outside_areas,
			bounds: building.bounds,
			min_level: NO_ROOMS_MIN_LEVEL,
			max_level: NO_ROOMS_MAX_LEVEL,
			basement: false,
		});
		let index = self.grid.buildings.len() - 1;
		self.refresh(index);
		index
	}

	/// Bounds, levels and the basement flag of a building from its rooms and outside areas.
	fn refresh(&mut self, index: usize) {
		let building = &self.grid.buildings[index];
		let all = building.rooms.iter().chain(&building.empty_outside);
		let bounds = all
			.clone()
			.flat_map(|&r| self.grid.rooms[r].rects.iter())
			.fold(Bounds::NOTHING, Bounds::including);
		let levels: Vec<i32> = building
			.rooms
			.iter()
			.map(|&r| self.grid.rooms[r].level)
			.collect();
		let basement = levels.first().is_some_and(|&level| level < 0);
		let building = &mut self.grid.buildings[index];
		building.bounds = bounds;
		building.min_level = levels.iter().copied().min().unwrap_or(NO_ROOMS_MIN_LEVEL);
		building.max_level = levels.iter().copied().max().unwrap_or(NO_ROOMS_MAX_LEVEL);
		building.basement = basement;
	}

	/// B7b: the one existing building the stamp's building touches, for a building with no room below level 0.
	fn merge_target(&self, building: &PendingBuilding) -> Option<usize> {
		if building.min_level() < 0 {
			return None;
		}
		let reach = widened(building.bounds, CANDIDATE_REACH);
		let mut found = None;
		for &(candidate, original_rooms) in &self.base {
			let existing = &self.grid.buildings[candidate];
			if !boxes_meet(existing.bounds, reach)
				|| !self.has_room_in(candidate, original_rooms, reach)
				|| existing.min_level < 0
				|| !self.touches(building, candidate)
			{
				continue;
			}
			if found.is_some() {
				return None;
			}
			found = Some(candidate);
		}
		found
	}

	/// B7b: one of the first `count` rooms (not outside areas) of the building meets the box.
	fn has_room_in(&self, building: usize, count: usize, reach: Bounds) -> bool {
		self.grid.buildings[building]
			.rooms
			.iter()
			.take(count)
			.any(|&r| {
				self.grid.rooms[r]
					.rects
					.iter()
					.any(|rect| rect_meets(rect, reach))
			})
	}

	/// B7b: a room of the stamp's building and a room of the existing one (rooms merged so far included) are on
	/// the same level and within one square of each other.
	fn touches(&self, building: &PendingBuilding, existing: usize) -> bool {
		building.rooms.iter().any(|mine| {
			self.grid.buildings[existing].rooms.iter().any(|&r| {
				let other = &self.grid.rooms[r];
				other.level == mine.level
					&& other
						.rects
						.iter()
						.any(|rect| mine.rects.iter().any(|m| rects_within_one(m, rect)))
			})
		})
	}

	/// B7c: the stamp's rooms and outside areas become the last ones of the existing building, which moves to
	/// the lower cell when the stamp's corner cell is lower in x or y.
	fn merge(&mut self, building: PendingBuilding, target: usize, result: &mut PlacedBuildings) {
		let mine = building.corner_cell();
		let theirs = corner_cell(self.grid.buildings[target].bounds);
		let cell = (mine.0.min(theirs.0), mine.1.min(theirs.1));
		if !self.grid.cells.contains_key(&cell) {
			result.lost += 1;
			return;
		}
		if mine != theirs {
			result.merged_across_cells += 1;
		}
		if cell != theirs {
			if !self.move_to_cell(target, theirs, cell) {
				result.lost += 1;
				return;
			}
			result.moved_to_lower_cell += 1;
		}
		let mut joined = MergedRooms {
			target,
			rooms: Vec::new(),
			outside_areas: Vec::new(),
		};
		for (room, is_outside) in building
			.rooms
			.into_iter()
			.map(|r| (r, false))
			.chain(building.outside_areas.into_iter().map(|r| (r, true)))
		{
			let mut room = room;
			room.id = cell_based_id(cell, self.lists.len(cell));
			room.cell = cell;
			self.grid.rooms.push(room);
			let index = self.grid.rooms.len() - 1;
			self.lists.push(cell, index);
			if is_outside {
				joined.outside_areas.push(index);
				self.grid.buildings[target].empty_outside.push(index);
			} else {
				joined.rooms.push(index);
				self.grid.buildings[target].rooms.push(index);
			}
		}
		self.refresh(target);
		self.remember_merge(joined);
		result.merged += 1;
	}

	fn remember_merge(&mut self, joined: MergedRooms) {
		match self.merged.iter_mut().find(|m| m.target == joined.target) {
			Some(known) => {
				known.rooms.extend(joined.rooms);
				known.outside_areas.extend(joined.outside_areas);
			}
			None => self.merged.push(joined),
		}
	}

	/// B7c: the existing building leaves its cell (its rooms leave the cell's room list, the cell is renumbered)
	/// and joins `to` as its last building with its rooms at the end of that cell's room list; `to` is
	/// renumbered. False when the building's own cell is missing.
	fn move_to_cell(&mut self, building: usize, from: CellPos, to: CellPos) -> bool {
		if !self.grid.cells.contains_key(&from) {
			return false;
		}
		if let Some(meta) = self.grid.cells.get_mut(&from) {
			meta.buildings.retain(|&b| b != building);
		}
		let rooms: Vec<usize> = {
			let b = &self.grid.buildings[building];
			b.rooms.iter().chain(&b.empty_outside).copied().collect()
		};
		let gone: HashSet<usize> = rooms.iter().copied().collect();
		if let Some(list) = self.lists.lists.get_mut(&from) {
			list.retain(|r| !gone.contains(r));
		}
		self.lists.renumber(self.grid, from);
		let number = self.grid.cells[&to].buildings.len();
		self.grid.buildings[building].id = cell_based_id(to, number);
		if let Some(meta) = self.grid.cells.get_mut(&to) {
			meta.buildings.push(building);
		}
		for room in rooms {
			self.lists.push(to, room);
		}
		self.lists.renumber(self.grid, to);
		true
	}

	/// B7e and the cells' room counts: added buildings' rooms enter the chunk room lists, then the merged rooms
	/// (so merged rooms are found last).
	fn finish(mut self) {
		let added = std::mem::take(&mut self.added);
		for building in added {
			let bounds = self.grid.buildings[building].bounds;
			let cell = self.grid.buildings[building].cell;
			if !self.grid.cells.contains_key(&cell) {
				continue;
			}
			let rooms: Vec<usize> = {
				let b = &self.grid.buildings[building];
				b.rooms.iter().chain(&b.empty_outside).copied().collect()
			};
			for room in rooms {
				self.grid.enter_room_in_chunks(room, bounds);
			}
		}
		for joined in std::mem::take(&mut self.merged) {
			let bounds = self.grid.buildings[joined.target].bounds;
			for room in joined.rooms.iter().chain(&joined.outside_areas) {
				self.grid.enter_room_in_chunks(*room, bounds);
			}
		}
		let counts: HashMap<CellPos, usize> = self
			.lists
			.lists
			.iter()
			.map(|(c, l)| (*c, l.len()))
			.collect();
		for (cell, meta) in &mut self.grid.cells {
			meta.room_count = counts.get(cell).copied().unwrap_or(0);
		}
	}
}

/// The box widened by `reach` squares on every side.
fn widened(bounds: Bounds, reach: i32) -> Bounds {
	Bounds {
		x: bounds.x.saturating_sub(reach),
		y: bounds.y.saturating_sub(reach),
		x2: bounds.x2.saturating_add(reach),
		y2: bounds.y2.saturating_add(reach),
	}
}

fn boxes_meet(a: Bounds, b: Bounds) -> bool {
	a.x < b.x2 && b.x < a.x2 && a.y < b.y2 && b.y < a.y2
}

fn rect_meets(rect: &SquareRect, area: Bounds) -> bool {
	rect.x < area.x2 && area.x < rect.x2() && rect.y < area.y2 && area.y < rect.y2()
}

/// B7b: the rectangles touch or overlap once one is grown by a square on every side.
fn rects_within_one(a: &SquareRect, b: &SquareRect) -> bool {
	let grown = Bounds {
		x: b.x.saturating_sub(1),
		y: b.y.saturating_sub(1),
		x2: b.x2().saturating_add(1),
		y2: b.y2().saturating_add(1),
	};
	rect_meets(a, grown)
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::maps::header::RoomRecord;
	use crate::maps::tests::{folder, header_bytes, room};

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

	fn run(
		grid: &mut MetaGrid,
		stamps: &[(&str, Stamp)],
		placements: &[Placement],
	) -> PlacedBuildings {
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
}
