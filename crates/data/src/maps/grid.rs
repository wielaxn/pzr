//! Squares, chunks, cells and legacy cells (spec map-files.md C1 to C5).

/// C1: squares per chunk side, chunks per cell side, squares per cell side.
pub const CHUNK_SQUARES: i32 = 8;
pub const CELL_CHUNKS: i32 = 32;
pub const CELL_SQUARES: i32 = CHUNK_SQUARES * CELL_CHUNKS;
/// C1: chunks in a cell, and squares in one level of a chunk.
pub const CHUNKS_PER_CELL: usize = (CELL_CHUNKS * CELL_CHUNKS) as usize;
pub const SQUARES_PER_CHUNK_LEVEL: usize = (CHUNK_SQUARES * CHUNK_SQUARES) as usize;
/// C2: the levels a chunk can hold.
pub const LOWEST_LEVEL: i32 = -32;
pub const HIGHEST_LEVEL: i32 = 31;
/// C3: the side of a legacy cell in squares.
pub const LEGACY_CELL_SQUARES: i32 = 300;

/// A cell position (cx, cy).
pub type CellPos = (i32, i32);
/// A chunk position in world chunks (wx, wy).
pub type ChunkPos = (i32, i32);

/// C1: the chunk holding a square coordinate (floor division).
pub fn chunk_of(square: i32) -> i32 {
    square.div_euclid(CHUNK_SQUARES)
}

/// C1: the cell holding a chunk coordinate.
pub fn cell_of_chunk(chunk: i32) -> i32 {
    chunk.div_euclid(CELL_CHUNKS)
}

/// C1: the cell holding a square coordinate.
pub fn cell_of_square(square: i32) -> i32 {
    square.div_euclid(CELL_SQUARES)
}

/// C3: the legacy cell holding a square coordinate.
pub fn legacy_cell_of_square(square: i32) -> i32 {
    square.div_euclid(LEGACY_CELL_SQUARES)
}

/// W2: the cell whose corner a legacy cell starts in (floor(300 a / 256)).
pub fn cell_of_legacy_cell(legacy: i32) -> i32 {
    cell_of_square(legacy.saturating_mul(LEGACY_CELL_SQUARES))
}

/// C1: a chunk's position inside its cell.
pub fn chunk_in_cell(chunk: ChunkPos) -> (i32, i32) {
    (
        chunk.0 - cell_of_chunk(chunk.0) * CELL_CHUNKS,
        chunk.1 - cell_of_chunk(chunk.1) * CELL_CHUNKS,
    )
}

/// Z1, P2: the chunk-x major index of a chunk inside its cell (32 lx + ly).
pub fn chunk_x_major_index(lx: i32, ly: i32) -> usize {
    (lx * CELL_CHUNKS + ly) as usize
}

/// C5: the cell of a file named `<prefix>X_Y<suffix>` (decimal, a minus sign allowed).
pub fn cell_of_file_name(name: &str, prefix: &str, suffix: &str) -> Option<CellPos> {
    let middle = name.strip_prefix(prefix)?.strip_suffix(suffix)?;
    let (x, y) = middle.split_once('_')?;
    Some((decimal(x)?, decimal(y)?))
}

fn decimal(text: &str) -> Option<i32> {
    let digits = text.strip_prefix('-').unwrap_or(text);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}

/// C5: the file names of a cell.
pub fn header_file_name(cell: CellPos) -> String {
    format!("{}_{}.lotheader", cell.0, cell.1)
}

pub fn squares_file_name(cell: CellPos) -> String {
    format!("world_{}_{}.lotpack", cell.0, cell.1)
}

pub fn collision_file_name(cell: CellPos) -> String {
    format!("chunkdata_{}_{}.bin", cell.0, cell.1)
}

/// C5: header files are `X_Y.lotheader`.
pub const HEADER_PREFIX: &str = "";
pub const HEADER_SUFFIX: &str = ".lotheader";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn negative_squares_floor_into_their_chunk_and_cell() {
        assert_eq!(chunk_of(-1), -1);
        assert_eq!(chunk_of(15), 1);
        assert_eq!(cell_of_square(-1), -1);
        assert_eq!(cell_of_chunk(33), 1);
        assert_eq!(chunk_in_cell((-1, 33)), (31, 1));
        assert_eq!(legacy_cell_of_square(7178), 23);
        assert_eq!(cell_of_legacy_cell(24), 28);
    }

    #[test]
    fn file_names_give_their_cell() {
        assert_eq!(
            cell_of_file_name("4_28.lotheader", "", ".lotheader"),
            Some((4, 28))
        );
        assert_eq!(
            cell_of_file_name("-3_-12.lotheader", "", ".lotheader"),
            Some((-3, -12))
        );
        assert_eq!(cell_of_file_name("4_28x.lotheader", "", ".lotheader"), None);
        assert_eq!(cell_of_file_name("+4_2.lotheader", "", ".lotheader"), None);
        assert_eq!(cell_of_file_name("4.lotheader", "", ".lotheader"), None);
        assert_eq!(header_file_name((4, 28)), "4_28.lotheader");
    }
}
