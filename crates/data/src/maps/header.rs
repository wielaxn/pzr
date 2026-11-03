//! The cell header `X_Y.lotheader` (spec map-files.md H1 to H7, Z1).

use super::MapFileError;
use super::bytes::ByteReader;
use super::grid::{CELL_SQUARES, CHUNK_SQUARES, CHUNKS_PER_CELL, CellPos, chunk_x_major_index};

/// H1: the optional magic and the versions read.
const HEADER_MAGIC: &[u8; 4] = b"LOTH";
const FIRST_VERSION: i32 = 0;
const LEVEL_RANGE_VERSION: i32 = 1;
/// The byte version 0 has after its tile table.
const VERSION_0_GAP_BYTES: usize = 1;

/// A rectangle of squares in world coordinates (H4): x, y, width, height.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SquareRect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl SquareRect {
    /// R4: rectangles are half open.
    pub fn holds(&self, x: i32, y: i32) -> bool {
        self.x <= x
            && x < self.x.saturating_add(self.width)
            && self.y <= y
            && y < self.y.saturating_add(self.height)
    }

    pub fn x2(&self) -> i32 {
        self.x.saturating_add(self.width)
    }

    pub fn y2(&self) -> i32 {
        self.y.saturating_add(self.height)
    }

    pub fn area(&self) -> i64 {
        i64::from(self.width) * i64::from(self.height)
    }
}

/// A meta object of a room (H4, H7): its type and world square.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MetaObject {
    pub kind: i32,
    pub x: i32,
    pub y: i32,
}

/// A room record as stored, made absolute (H4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoomRecord {
    /// Not trimmed (H3).
    pub name: String,
    pub level: i32,
    pub rects: Vec<SquareRect>,
    pub meta_objects: Vec<MetaObject>,
}

/// A cell header.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CellHeader {
    pub cell: CellPos,
    pub version: i32,
    /// The cell's tile table, trimmed (H3).
    pub tiles: Vec<String>,
    pub lowest_level: i32,
    pub highest_level: i32,
    pub rooms: Vec<RoomRecord>,
    /// Each building's room numbers (0-based positions in `rooms`).
    pub buildings: Vec<Vec<i32>>,
    /// Z1: the stored zombie intensity, chunk-x major (32 lx + ly).
    pub intensity: Vec<u8>,
    /// Bytes after the intensity table.
    pub trailing_bytes: usize,
}

impl CellHeader {
    /// An empty header for a cell whose file is unreadable (H2): no tiles, rooms, buildings or intensity.
    pub fn empty(cell: CellPos) -> CellHeader {
        CellHeader {
            cell,
            version: LEVEL_RANGE_VERSION,
            tiles: Vec::new(),
            lowest_level: 0,
            highest_level: 0,
            rooms: Vec::new(),
            buildings: Vec::new(),
            intensity: vec![0; CHUNKS_PER_CELL],
            trailing_bytes: 0,
        }
    }

    /// Z1: the stored intensity of chunk (lx, ly) of the cell.
    pub fn stored_intensity(&self, lx: i32, ly: i32) -> u8 {
        self.intensity
            .get(chunk_x_major_index(lx, ly))
            .copied()
            .unwrap_or(0)
    }
}

/// Reads a cell header (H1 to H5). Room and meta object positions become world squares (H4). Never panics.
pub fn read_cell_header(bytes: &[u8], cell: CellPos) -> Result<CellHeader, MapFileError> {
    let mut reader = ByteReader::new(bytes);
    let short = |what: &str| MapFileError::new(format!("cell header ends inside {what}"));
    reader.skip_if(HEADER_MAGIC);
    let version = reader.number().ok_or_else(|| short("the version"))?;
    if version != FIRST_VERSION && version != LEVEL_RANGE_VERSION {
        return Err(MapFileError::new(format!("unsupported version {version}")));
    }
    let tiles = read_tile_table(&mut reader).ok_or_else(|| short("the tile table"))?;
    if version == FIRST_VERSION {
        reader
            .take(VERSION_0_GAP_BYTES)
            .ok_or_else(|| short("the tile table"))?;
    }
    read_chunk_size(&mut reader)?;
    let (lowest_level, highest_level) =
        read_levels(&mut reader, version).ok_or_else(|| short("the levels"))?;
    let origin = (cell.0 * CELL_SQUARES, cell.1 * CELL_SQUARES);
    let rooms = read_rooms(&mut reader, origin).ok_or_else(|| short("the rooms"))?;
    let buildings = read_buildings(&mut reader).ok_or_else(|| short("the buildings"))?;
    let intensity = reader
        .take(CHUNKS_PER_CELL)
        .ok_or_else(|| short("the zombie intensity"))?
        .to_vec();
    Ok(CellHeader {
        cell,
        version,
        tiles,
        lowest_level,
        highest_level,
        rooms,
        buildings,
        intensity,
        trailing_bytes: reader.remaining(),
    })
}

fn read_tile_table(reader: &mut ByteReader<'_>) -> Option<Vec<String>> {
    let count = reader.count()?;
    (0..count)
        .map(|_| reader.text().map(|t| t.trim().to_owned()))
        .collect()
}

/// H2: the chunk size must be 8 by 8.
fn read_chunk_size(reader: &mut ByteReader<'_>) -> Result<(), MapFileError> {
    let size = reader.number().zip(reader.number());
    match size {
        Some((CHUNK_SQUARES, CHUNK_SQUARES)) => Ok(()),
        Some((w, h)) => Err(MapFileError::new(format!("chunk size {w} by {h}"))),
        None => Err(MapFileError::new("cell header ends inside the chunk size")),
    }
}

/// Version 0: one number L (levels 0 to L - 1); version 1: the lowest and highest level.
fn read_levels(reader: &mut ByteReader<'_>, version: i32) -> Option<(i32, i32)> {
    if version == FIRST_VERSION {
        return Some((0, reader.number()?.saturating_sub(1)));
    }
    Some((reader.number()?, reader.number()?))
}

fn read_rooms(reader: &mut ByteReader<'_>, origin: (i32, i32)) -> Option<Vec<RoomRecord>> {
    let count = reader.count()?;
    (0..count).map(|_| read_room(reader, origin)).collect()
}

fn read_room(reader: &mut ByteReader<'_>, origin: (i32, i32)) -> Option<RoomRecord> {
    let name = reader.text()?;
    let level = reader.number()?;
    let rect_count = reader.count()?;
    let mut rects = Vec::with_capacity(rect_count);
    for _ in 0..rect_count {
        let (x, y) = (reader.number()?, reader.number()?);
        rects.push(SquareRect {
            x: x.saturating_add(origin.0),
            y: y.saturating_add(origin.1),
            width: reader.number()?,
            height: reader.number()?,
        });
    }
    let object_count = reader.count()?;
    let mut meta_objects = Vec::with_capacity(object_count);
    for _ in 0..object_count {
        let kind = reader.number()?;
        let (x, y) = (reader.number()?, reader.number()?);
        meta_objects.push(MetaObject {
            kind,
            x: x.saturating_add(origin.0),
            y: y.saturating_add(origin.1),
        });
    }
    Some(RoomRecord {
        name,
        level,
        rects,
        meta_objects,
    })
}

fn read_buildings(reader: &mut ByteReader<'_>) -> Option<Vec<Vec<i32>>> {
    let count = reader.count()?;
    (0..count)
        .map(|_| {
            let rooms = reader.count()?;
            (0..rooms).map(|_| reader.number()).collect()
        })
        .collect()
}
