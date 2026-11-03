//! Zombie intensity of a chunk (spec map-files.md Z1, Z2): the stored value of the first folder, highest priority
//! first, that has the cell and the legacy cell of the chunk's corner square.

use super::grid::{CELL_SQUARES, CHUNK_SQUARES, CellPos, legacy_cell_of_square};
use super::meta::MetaGrid;

/// Z2: the value of chunk (lx, ly) of a cell (Lua `getUnadjustedZombieIntensity()`); 0 when no folder holding the
/// cell has the legacy cell of the chunk's corner square.
pub fn chunk_intensity(grid: &MetaGrid, cell: CellPos, (lx, ly): (i32, i32)) -> u8 {
    let corner_x = cell.0 * CELL_SQUARES + lx * CHUNK_SQUARES;
    let corner_y = cell.1 * CELL_SQUARES + ly * CHUNK_SQUARES;
    let (ax, ay) = (
        legacy_cell_of_square(corner_x),
        legacy_cell_of_square(corner_y),
    );
    grid.folders
        .iter()
        .enumerate()
        .find(|(_, f)| f.has_cell(cell) && f.has_legacy_cell(ax, ay))
        .and_then(|(priority, _)| grid.header(priority, cell))
        .map_or(0, |h| h.stored_intensity(lx, ly))
}
