//! The meta grid: every cell header of the loaded folders combined into cells, rooms and buildings, the
//! building list and the room lists of chunks (spec map-files.md W1, W2, W5, R1 to R7, Z2).

use std::collections::{BTreeMap, BTreeSet, HashMap};

use super::folder::MapFolder;
use super::grid::{
    CELL_CHUNKS, CellPos, ChunkPos, cell_of_square, chunk_of, legacy_cell_of_square,
};
use super::header::CellHeader;
use super::rooms::{Bounds, Building, Room, cell_based_id, is_empty_outside_name, make_building};

/// One cell of the meta grid (R7).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MetaCell {
    /// Rooms of every folder that has the cell (R1, W1), kept building or not (W2).
    pub room_count: usize,
    /// Buildings kept in the cell (W2), indices into [`MetaGrid::buildings`].
    pub buildings: Vec<usize>,
}

/// The meta grid of the loaded map folders.
#[derive(Debug, Clone)]
pub struct MetaGrid {
    /// The folders in priority order (first is highest).
    pub folders: Vec<MapFolder>,
    pub cells: BTreeMap<CellPos, MetaCell>,
    pub rooms: Vec<Room>,
    /// Every kept building (W2), in the order read.
    pub buildings: Vec<Building>,
    /// R6, W5: the building list, indices into `buildings` (a building may be listed more than once).
    pub building_list: Vec<usize>,
    /// Problems met while reading (unreadable headers, H2), as text for the log.
    pub problems: Vec<String>,
    headers: HashMap<(usize, CellPos), CellHeader>,
    /// R5: each chunk's room list, indices into `rooms`.
    chunk_rooms: HashMap<ChunkPos, Vec<usize>>,
}

impl MetaGrid {
    /// Reads every cell header of the folders (priority order) and builds the grid (W1, W2, R1 to R7).
    pub fn load(folders: Vec<MapFolder>) -> MetaGrid {
        let mut grid = MetaGrid {
            folders,
            cells: BTreeMap::new(),
            rooms: Vec::new(),
            buildings: Vec::new(),
            building_list: Vec::new(),
            problems: Vec::new(),
            headers: HashMap::new(),
            chunk_rooms: HashMap::new(),
        };
        let all_cells: BTreeSet<CellPos> = grid
            .folders
            .iter()
            .flat_map(|f| f.cells.iter().copied())
            .collect();
        for cell in all_cells {
            for priority in 0..grid.folders.len() {
                if grid.folders[priority].has_cell(cell) {
                    grid.read_cell_of_folder(priority, cell);
                }
            }
        }
        grid.make_building_list();
        grid.enter_buildings_in_other_cells();
        grid
    }

    /// The header a folder holds for a cell, when it has the cell.
    pub fn header(&self, folder: usize, cell: CellPos) -> Option<&CellHeader> {
        self.headers.get(&(folder, cell))
    }

    /// W2: a folder of higher priority than `priority` has the legacy cell of the square (x, y).
    pub fn legacy_cell_taken_above(&self, priority: usize, x: i32, y: i32) -> bool {
        let (ax, ay) = (legacy_cell_of_square(x), legacy_cell_of_square(y));
        self.folders[..priority.min(self.folders.len())]
            .iter()
            .any(|f| f.has_legacy_cell(ax, ay))
    }

    /// R1, R2, W2: one folder's header of a cell: its rooms appended to the cell's list, its buildings made and
    /// those whose corner's legacy cell no higher folder has kept. An unreadable header gives nothing (H2).
    fn read_cell_of_folder(&mut self, priority: usize, cell: CellPos) {
        let mut header = match self.folders[priority].read_header(cell) {
            Ok(header) => header,
            Err(e) => {
                let folder = &self.folders[priority].name;
                self.problems.push(format!("{folder}: {e}"));
                CellHeader::empty(cell)
            }
        };
        let meta = self.cells.entry(cell).or_default();
        let base = meta.room_count;
        meta.room_count += header.rooms.len();
        let first_room = self.rooms.len();
        for (n, record) in std::mem::take(&mut header.rooms).into_iter().enumerate() {
            let bounds = Bounds::of_rects(&record.rects);
            self.rooms.push(Room {
                id: cell_based_id(cell, base + n),
                cell,
                area: record.rects.iter().map(|r| r.area()).sum(),
                empty_outside: is_empty_outside_name(&record.name),
                name: record.name,
                level: record.level,
                rects: record.rects,
                meta_objects: record.meta_objects,
                bounds,
            });
        }
        let header_rooms = first_room..self.rooms.len();
        for (n, members) in std::mem::take(&mut header.buildings).iter().enumerate() {
            let id = cell_based_id(cell, n);
            let building = make_building(
                &self.rooms,
                header_rooms.clone(),
                members,
                (id, cell, priority),
            );
            if !self.legacy_cell_taken_above(priority, building.bounds.x, building.bounds.y) {
                self.cells
                    .entry(cell)
                    .or_default()
                    .buildings
                    .push(self.buildings.len());
                self.buildings.push(building);
            }
        }
        self.headers.insert((priority, cell), header);
    }

    /// W5, R5: folder by folder, cell by cell, every building kept in the cell that no folder before the current
    /// one covers with a legacy cell is listed, and its rooms enter the chunks of that cell.
    fn make_building_list(&mut self) {
        for priority in 0..self.folders.len() {
            for &cell in &self.folders[priority].cells.clone() {
                let kept = self
                    .cells
                    .get(&cell)
                    .map(|c| c.buildings.clone())
                    .unwrap_or_default();
                for b in kept {
                    let corner = (self.buildings[b].bounds.x, self.buildings[b].bounds.y);
                    if !self.legacy_cell_taken_above(priority, corner.0, corner.1) {
                        self.building_list.push(b);
                        self.enter_building_in_cell(b, cell);
                    }
                }
            }
        }
    }

    /// R5: a listed building whose bounds cover more than one cell enters the chunks of the other cells it covers
    /// (cells some folder has), after every building has entered its own cell.
    fn enter_buildings_in_other_cells(&mut self) {
        let Some(extent) = self.cell_extent() else {
            return;
        };
        for listed in 0..self.building_list.len() {
            let b = self.building_list[listed];
            let bounds = self.buildings[b].bounds;
            let corner = (cell_of_square(bounds.x), cell_of_square(bounds.y));
            let far_x = cell_of_square(bounds.x2.saturating_sub(1)).min(extent.2);
            let far_y = cell_of_square(bounds.y2.saturating_sub(1)).min(extent.3);
            for cy in corner.1.max(extent.1)..=far_y {
                for cx in corner.0.max(extent.0)..=far_x {
                    let cell = (cx, cy);
                    if cell != corner && self.folders.iter().any(|f| f.has_cell(cell)) {
                        self.enter_building_in_cell(b, cell);
                    }
                }
            }
        }
    }

    /// The lowest and highest cell x and y of the folders.
    fn cell_extent(&self) -> Option<(i32, i32, i32, i32)> {
        let cells = || self.cells.keys();
        Some((
            cells().map(|c| c.0).min()?,
            cells().map(|c| c.1).min()?,
            cells().map(|c| c.0).max()?,
            cells().map(|c| c.1).max()?,
        ))
    }

    /// R5: the building's rooms, then its outside areas, enter the room list of each chunk of `cell` their bounds
    /// overlap (chunk range floor(x / 8) .. floor((x2 - 1) / 8)).
    fn enter_building_in_cell(&mut self, b: usize, cell: CellPos) {
        let building = &self.buildings[b];
        let rooms: Vec<usize> = building
            .rooms
            .iter()
            .chain(&building.empty_outside)
            .copied()
            .collect();
        let cell_chunks_x = cell.0 * CELL_CHUNKS..(cell.0 + 1) * CELL_CHUNKS;
        let cell_chunks_y = cell.1 * CELL_CHUNKS..(cell.1 + 1) * CELL_CHUNKS;
        for room in rooms {
            let bounds = self.rooms[room].bounds;
            let wx_last = chunk_of(bounds.x2.saturating_sub(1)).min(cell_chunks_x.end - 1);
            let wy_last = chunk_of(bounds.y2.saturating_sub(1)).min(cell_chunks_y.end - 1);
            for wy in chunk_of(bounds.y).max(cell_chunks_y.start)..=wy_last {
                for wx in chunk_of(bounds.x).max(cell_chunks_x.start)..=wx_last {
                    self.chunk_rooms.entry((wx, wy)).or_default().push(room);
                }
            }
        }
    }

    /// R5: the room list of a chunk (indices into `rooms`).
    pub fn rooms_of_chunk(&self, chunk: ChunkPos) -> &[usize] {
        self.chunk_rooms.get(&chunk).map_or(&[], Vec::as_slice)
    }

    /// R4: the room of a square: the last room of its chunk's list, not an outside area, on level z, with a
    /// rectangle holding the square.
    pub fn room_at(&self, x: i32, y: i32, z: i32) -> Option<&Room> {
        self.rooms_of_chunk((chunk_of(x), chunk_of(y)))
            .iter()
            .rev()
            .map(|&r| &self.rooms[r])
            .find(|r| !r.empty_outside && r.level == z && r.holds(x, y))
    }

    /// R5: the outside area of a square: the first outside area of its chunk's list on level z holding it.
    pub fn empty_outside_at(&self, x: i32, y: i32, z: i32) -> Option<&Room> {
        self.rooms_of_chunk((chunk_of(x), chunk_of(y)))
            .iter()
            .map(|&r| &self.rooms[r])
            .find(|r| r.empty_outside && r.level == z && r.holds(x, y))
    }

    /// The listed buildings in list order (R6).
    pub fn listed_buildings(&self) -> impl Iterator<Item = &Building> {
        self.building_list.iter().map(|&b| &self.buildings[b])
    }
}
