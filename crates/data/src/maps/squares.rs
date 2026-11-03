//! The cell squares file `world_X_Y.lotpack` (spec map-files.md P1 to P7): the chunk table and the run-length
//! square lists that give each square its tile numbers.

use super::MapFileError;
use super::bytes::ByteReader;
use super::grid::{
    CHUNK_SQUARES, CHUNKS_PER_CELL, HIGHEST_LEVEL, LOWEST_LEVEL, chunk_x_major_index,
};

/// P1: the optional magic and the versions read.
const SQUARES_MAGIC: &[u8; 4] = b"LOTP";
const NEWEST_SQUARES_VERSION: i32 = 1;
/// P2: bytes per chunk table entry (the low 4 bytes hold the offset).
const CHUNK_ENTRY_BYTES: usize = 8;
/// P3: the square marker of a run of empty squares, and the counts that mean an empty square.
const EMPTY_RUN_MARKER: i32 = -1;
const LARGEST_EMPTY_COUNT: i32 = 1;

/// The chunk table of a squares file: where each chunk's data starts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChunkTable {
    pub version: i32,
    /// Bytes from the file start to the end of the chunk table.
    pub table_end: usize,
    /// P2: the start of chunk (lx, ly) at index 32 lx + ly; `None` for an offset that cannot be one.
    offsets: Vec<Option<usize>>,
}

/// The bytes needed to read a chunk table, with the magic.
pub const CHUNK_TABLE_BYTES: usize = 12 + CHUNKS_PER_CELL * CHUNK_ENTRY_BYTES;

impl ChunkTable {
    /// Where chunk (lx, ly) of the cell starts.
    pub fn chunk_start(&self, lx: i32, ly: i32) -> Option<usize> {
        self.offsets
            .get(chunk_x_major_index(lx, ly))
            .copied()
            .flatten()
    }

    /// Where chunk (lx, ly) ends: the next chunk start after it, else the file end.
    pub fn chunk_end(&self, start: usize, file_length: usize) -> usize {
        self.offsets
            .iter()
            .flatten()
            .copied()
            .filter(|&o| o > start)
            .min()
            .unwrap_or(file_length)
            .min(file_length)
    }
}

/// P1, P2: reads the chunk table from the start of a squares file (at least [`CHUNK_TABLE_BYTES`] bytes, or the
/// whole file).
pub fn read_chunk_table(bytes: &[u8]) -> Result<ChunkTable, MapFileError> {
    let mut reader = ByteReader::new(bytes);
    let short = || MapFileError::new("squares file ends inside the chunk table");
    let version = if reader.skip_if(SQUARES_MAGIC) {
        reader.number().ok_or_else(short)?
    } else {
        0
    };
    if !(0..=NEWEST_SQUARES_VERSION).contains(&version) {
        return Err(MapFileError::new(format!(
            "unsupported squares version {version}"
        )));
    }
    reader.number().ok_or_else(short)?;
    let mut offsets = Vec::with_capacity(CHUNKS_PER_CELL);
    for _ in 0..CHUNKS_PER_CELL {
        let entry = reader.take(CHUNK_ENTRY_BYTES).ok_or_else(short)?;
        let low = i32::from_le_bytes([entry[0], entry[1], entry[2], entry[3]]);
        offsets.push(usize::try_from(low).ok());
    }
    Ok(ChunkTable {
        version,
        table_end: reader.position(),
        offsets,
    })
}

/// One square that holds tiles: its position inside the chunk, its level, and its tile numbers (indices into the
/// header's tile table) as a range of [`ChunkSquares::tiles`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SquareEntry {
    pub x: u8,
    pub y: u8,
    pub z: i32,
    /// P4: the stored room number (not used for rooms, R4).
    pub stored_room: i32,
    first_tile: u32,
    tile_count: u32,
}

/// The squares of one chunk that hold tiles, in file order (level, then x, then y), with their tile numbers in
/// one shared list so reading allocates per chunk, not per square.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChunkSquares {
    pub squares: Vec<SquareEntry>,
    pub tiles: Vec<i32>,
    /// Bytes the chunk's data used.
    pub bytes_read: usize,
}

impl ChunkSquares {
    /// The tile numbers of a square, in file order.
    pub fn tiles_of(&self, square: &SquareEntry) -> &[i32] {
        let start = square.first_tile as usize;
        &self.tiles[start..start + square.tile_count as usize]
    }
}

/// P3: the levels a chunk's data lists: the header's level range clamped to what a chunk holds (C2).
pub fn listed_levels(lowest: i32, highest: i32) -> std::ops::RangeInclusive<i32> {
    lowest.max(LOWEST_LEVEL)..=highest.min(HIGHEST_LEVEL)
}

/// P3, P7: reads one chunk's squares from its data (`bytes` starts at the chunk's offset). A chunk whose data
/// ends early is an error: it places nothing. Never panics.
pub fn read_chunk_squares(
    bytes: &[u8],
    levels: std::ops::RangeInclusive<i32>,
) -> Result<ChunkSquares, MapFileError> {
    let mut reader = ByteReader::new(bytes);
    let mut chunk = ChunkSquares::default();
    let mut empty_run_left: i64 = 0;
    for z in levels {
        for x in 0..CHUNK_SQUARES as u8 {
            for y in 0..CHUNK_SQUARES as u8 {
                if empty_run_left > 0 {
                    empty_run_left -= 1;
                    continue;
                }
                empty_run_left = read_square(&mut reader, &mut chunk, (x, y, z))?;
            }
        }
    }
    chunk.bytes_read = reader.position();
    Ok(chunk)
}

/// One square of P3; returns how many squares after it the empty run still covers.
fn read_square(
    reader: &mut ByteReader<'_>,
    chunk: &mut ChunkSquares,
    (x, y, z): (u8, u8, i32),
) -> Result<i64, MapFileError> {
    let short = || MapFileError::new("chunk data ends inside a square");
    let count = reader.number().ok_or_else(short)?;
    if count == EMPTY_RUN_MARKER {
        let run = reader.number().ok_or_else(short)?;
        return Ok(if run > 0 { i64::from(run) - 1 } else { 0 });
    }
    if count <= LARGEST_EMPTY_COUNT {
        return Ok(0);
    }
    let stored_room = reader.number().ok_or_else(short)?;
    let first_tile = chunk.tiles.len() as u32;
    for _ in 1..count {
        chunk.tiles.push(reader.number().ok_or_else(short)?);
    }
    chunk.squares.push(SquareEntry {
        x,
        y,
        z,
        stored_room,
        first_tile,
        tile_count: (count - 1) as u32,
    });
    Ok(0)
}
